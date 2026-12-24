use super::*;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, MbpEntry, kindle_mbp, write_kindle};

const QUOTE: &str = "Fear is the mind-killer.";

fn dune() -> KindleBook {
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![
        vec!["The first paragraph.".into()],
        vec![
            "I must not fear. Fear is the mind-killer.".into(),
            "Fear is the mind-killer. Again.".into(),
        ],
        vec!["The end.".into()],
    ];
    KindleBook::new("documents/Dune - Frank Herbert.mobi", spec, 0x0000_ABCD)
}

fn device() -> (tempfile::TempDir, KindleDevice, KindleBook) {
    let root = tempfile::tempdir().unwrap();
    let mut book = dune();
    let start = book.position_of(QUOTE, 1);
    let end = start + QUOTE.len() as u32;
    let note_at = book.position_of("Again.", 0);
    let length = book.html().len() as u32;
    book.mbp = Some(kindle_mbp(
        "Dune",
        book.uid,
        length / 2,
        1_790_000_000,
        &[
            MbpEntry::Highlight {
                start,
                end,
                text: QUOTE.into(),
            },
            MbpEntry::Note {
                start: note_at,
                end: note_at + 6,
                text: "Said twice.".into(),
            },
        ],
    ));
    let emma = KindleBook::new(
        "documents/Jane Austen/Emma - Jane Austen.mobi",
        BookSpec::new("Emma", "Jane Austen"),
        7,
    );
    let mount = root.path().join("Kindle");
    write_kindle(&mount, &[book.clone(), emma]);
    let device = detect(root.path()).remove(0);
    (root, device, book)
}

#[test]
fn a_kindle_is_found_by_its_folders_and_a_kobo_is_not() {
    let (root, device, _) = device();
    assert_eq!(device.name, "Kindle");
    assert_eq!(device.generation, Generation::Classic);
    let kobo = root.path().join("KOBOeReader");
    std::fs::create_dir_all(kobo.join(".kobo")).unwrap();
    std::fs::create_dir_all(kobo.join("documents")).unwrap();
    std::fs::create_dir_all(kobo.join("system")).unwrap();
    let drive = root.path().join("USB");
    std::fs::create_dir_all(drive.join("documents")).unwrap();
    assert_eq!(detect(root.path()).len(), 1);
    let copy = root.path().join("ca7d69c6");
    std::fs::create_dir_all(copy.join("documents")).unwrap();
    std::fs::create_dir_all(copy.join("system")).unwrap();
    std::fs::write(copy.join("system/userannotlog"), b"").unwrap();
    assert_eq!(KindleDevice::at(&copy).unwrap().name, "Kindle");
}

#[test]
fn a_kindle_of_firmware_5_is_modern_and_tells_its_firmware() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    std::fs::create_dir_all(mount.join("documents")).unwrap();
    std::fs::create_dir_all(mount.join("system")).unwrap();
    std::fs::write(
        mount.join("system/version.txt"),
        "Kindle 5.16.2.1.1 (4232540007) \n",
    )
    .unwrap();
    let device = KindleDevice::at(&mount).unwrap();
    assert_eq!(device.generation, Generation::Modern);
    assert_eq!(device.firmware().as_deref(), Some("5.16.2.1.1"));
    let missing: Vec<DeviceFeature> = device.unavailable().iter().map(|u| u.feature).collect();
    assert!(!missing.contains(&DeviceFeature::Firmware));
    assert!(!missing.contains(&DeviceFeature::MyWords));
    assert!(missing.contains(&DeviceFeature::Collections));
    let colours = device
        .unavailable()
        .into_iter()
        .find(|u| u.feature == DeviceFeature::HighlightColors)
        .unwrap();
    assert_eq!(colours.reason, text!("kindle-lacks-modern-colours"));
}

#[test]
fn a_kindle_of_firmware_before_5_4_2_lacks_my_words() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    std::fs::create_dir_all(mount.join("documents/Dune.sdr")).unwrap();
    std::fs::create_dir_all(mount.join("system")).unwrap();
    let my_words = |lacks: &[UnavailableFeature]| -> Vec<String> {
        lacks
            .iter()
            .filter(|u| u.feature == DeviceFeature::MyWords)
            .map(|u| u.reason.clone())
            .collect()
    };
    let words = ryn_text::text!("sync-carries-my-words");
    for (version, lacks_words) in [
        (None, true),
        (Some("5.3.7.3"), true),
        (Some("5.4"), true),
        (Some("5.4.1"), true),
        (Some("5.4.2"), false),
        (Some("5.4.2.1"), false),
        (Some("5.10"), false),
        (Some("5.16.2.1.1"), false),
    ] {
        if let Some(version) = version {
            let text = format!("Kindle {version} (1234567890)\n");
            std::fs::write(mount.join("system/version.txt"), text).unwrap();
        }
        let device = KindleDevice::at(&mount).unwrap();
        assert_eq!(device.generation, Generation::Modern);
        let lacks = device.unavailable();
        let reasons = my_words(&lacks);
        assert_eq!(reasons.len(), usize::from(lacks_words), "{version:?}");
        assert!(reasons.iter().all(|r| r.contains("5.4.2")), "{reasons:?}");
        let lacks: Vec<DeviceFeature> = lacks.iter().map(|u| u.feature).collect();
        let carries =
            ryn_api::devices::direction_carries(ryn_api::SyncDirection::FromDevice, &lacks);
        assert_eq!(carries.contains(&words), !lacks_words, "{version:?}");

        let hidden = my_words(&device.unavailable_over_mtp(true, false));
        assert_eq!(hidden, [text!("kindle-mtp-lacks-words")], "{version:?}");
    }
    std::fs::remove_file(mount.join("system/version.txt")).unwrap();
    std::fs::create_dir_all(mount.join("system/vocabulary")).unwrap();
    let device = KindleDevice::at(&mount).unwrap();
    assert_eq!(my_words(&device.unavailable()), [""; 0]);
}

#[test]
fn a_classic_kindle_lacks_what_firmware_1_to_4_cannot_do() {
    let (_root, device, _) = device();
    let missing: Vec<DeviceFeature> = device.unavailable().iter().map(|u| u.feature).collect();
    for feature in [
        DeviceFeature::Model,
        DeviceFeature::Firmware,
        DeviceFeature::Status,
        DeviceFeature::Rating,
        DeviceFeature::TimeSpent,
        DeviceFeature::HighlightColors,
        DeviceFeature::HighlightsToDevice,
        DeviceFeature::MyWords,
    ] {
        assert!(missing.contains(&feature), "{feature:?}");
    }
    assert!(!missing.contains(&DeviceFeature::ProgressToDevice));
    assert!(!missing.contains(&DeviceFeature::Collections));
    assert!(!missing.contains(&DeviceFeature::CollectionsToDevice));
    assert!(device.unavailable().iter().all(|u| !u.reason.is_empty()));
}

#[test]
fn the_books_have_their_progress_and_the_time_of_the_last_reading() {
    let (_root, device, book) = device();
    let books = device.list_books();
    assert_eq!(books.len(), 2);
    let dune = books.iter().find(|b| b.title == "Dune").unwrap();
    assert_eq!(dune.path, book.path);
    assert_eq!(dune.content_id, book.path);
    assert_eq!(dune.attribution.as_deref(), Some("Frank Herbert"));
    let percent = dune.percent_read.unwrap();
    assert!((49.0..=51.0).contains(&percent), "{percent}");
    assert_eq!(dune.last_read, Some(Timestamp(1_790_000_000_000)));
    let emma = books.iter().find(|b| b.title == "Emma").unwrap();
    assert_eq!(emma.percent_read, None);
    assert_eq!(emma.last_read, None);
    assert_eq!(device.book_count(), 2);
}

#[test]
fn highlights_and_notes_come_with_their_text_and_place() {
    let (_root, device, book) = device();
    let found = device.read_annotations();
    assert_eq!(found.len(), 2);
    let highlight = found.iter().find(|a| a.note.is_none()).unwrap();
    assert_eq!(highlight.text, QUOTE);
    assert_eq!(highlight.book_path, book.path);
    assert_eq!(highlight.chapter_index, Some(1));
    assert_eq!(highlight.color, None);
    let note = found.iter().find(|a| a.note.is_some()).unwrap();
    assert_eq!(note.text, "Again.");
    assert_eq!(note.note.as_deref(), Some("Said twice."));
    assert_eq!(note.kind, AnnotationKind::Note);
    assert_eq!(device.read_annotations()[0].id, found[0].id);
}

#[test]
fn a_capture_anchors_the_highlight_in_the_library_epub() {
    let (_root, device, book) = device();
    let epub = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(epub.path(), ryn_fixtures::books::epub(&book.spec)).unwrap();
    let library = ryn_formats::BookText::open(epub.path()).unwrap();
    let text = capture::KindleText::open(&device.mount.join(&book.path)).unwrap();
    let highlight = device
        .read_annotations()
        .into_iter()
        .find(|a| a.note.is_none())
        .unwrap();
    let captured = capture::capture(&text, Some((&library, "e0e0")), &highlight).unwrap();
    let anchor = captured.anchor.unwrap();
    let chapter = library.chapter(&anchor.chapter).unwrap();
    let range = anchor.start as usize..anchor.end as usize;
    assert_eq!(chapter.slice(range.clone()), QUOTE);
    assert_eq!(range.start, chapter.text().rfind(QUOTE).unwrap());
}

#[test]
fn progress_goes_to_the_mbp_file_after_a_backup() {
    let (root, device, book) = device();
    let backups = root.path().join("backups");
    let before = std::fs::read(device.mount.join("documents/Dune - Frank Herbert.mbp")).unwrap();
    let report = device
        .write_progress(
            &[write::ProgressChange {
                path: book.path.clone(),
                percent: 80,
                last_read: None,
            }],
            &backups,
            Timestamp(1_795_000_000_000),
        )
        .unwrap();
    assert_eq!(report.progress, 1);
    let dune = device
        .list_books()
        .into_iter()
        .find(|b| b.title == "Dune")
        .unwrap();
    assert_eq!(dune.percent_read.map(|p| p.round()), Some(80.0));
    assert_eq!(dune.last_read, Some(Timestamp(1_795_000_000_000)));
    let copy = report.backup.join("documents/Dune - Frank Herbert.mbp");
    assert_eq!(std::fs::read(copy).unwrap(), before);
    assert_eq!(device.read_annotations().len(), 2);
    let names: Vec<String> = std::fs::read_dir(device.mount.join("documents"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(names.iter().all(|n| !n.ends_with(".partial")), "{names:?}");
}

#[test]
fn a_book_that_the_kindle_has_not_opened_takes_no_progress() {
    let (root, device, _) = device();
    let emma = "documents/Jane Austen/Emma - Jane Austen.mobi";
    let reason = device.progress_target(emma).unwrap_err();
    assert!(reason.contains("has not opened"), "{reason}");
    let result = device.write_progress(
        &[write::ProgressChange {
            path: emma.into(),
            percent: 10,
            last_read: None,
        }],
        &root.path().join("backups"),
        Timestamp(1),
    );
    assert!(result.is_err());
}

#[test]
fn removing_a_book_removes_its_sidecars_and_its_empty_folder() {
    let (_root, device, book) = device();
    let emma = "documents/Jane Austen/Emma - Jane Austen.mobi";
    let folder = device.mount.join("documents/Jane Austen");
    std::fs::write(folder.join("Emma - Jane Austen.apnx"), b"pages").unwrap();
    std::fs::create_dir_all(folder.join("Emma - Jane Austen.sdr")).unwrap();
    std::fs::write(folder.join("Emma - Jane Austen.sdr/x.mbs"), b"x").unwrap();
    assert!(device.remove_book(emma).unwrap());
    assert!(!folder.exists());
    assert!(device.mount.join("documents").is_dir());
    assert!(device.mount.join(&book.path).is_file());
    assert!(!device.remove_book(emma).unwrap());
    for bad in ["../x.mobi", ".readwyn/device-id", "", "documents//x.mobi"] {
        assert!(device.remove_book(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_device_path_keeps_every_script() {
    assert_eq!(
        device_path("அறம்", &["ஜெயமோகன்".into()]),
        "documents/அறம் - ஜெயமோகன்.mobi"
    );
    assert_eq!(
        device_path("What? A: Title", &[]),
        "documents/What_ A_ Title.mobi"
    );
}

#[test]
fn the_device_id_lives_in_the_readwyn_folder() {
    let (_root, device, _) = device();
    assert_eq!(device.device_id(), None);
    device
        .write_device_id("6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d")
        .unwrap();
    assert_eq!(
        device.device_id().as_deref(),
        Some("6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d")
    );
    assert_eq!(
        device_key("6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d"),
        "kindle:6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d"
    );
    assert_eq!(device.book_count(), 2);
}

#[test]
#[ignore = "on request, the images of the owner: needs the Kindle image mounted at RYN_KINDLE_MOUNT"]
fn reads_the_kindle_image() {
    let mount = PathBuf::from(std::env::var("RYN_KINDLE_MOUNT").unwrap());
    let device = KindleDevice::at(&mount).expect("a Kindle");
    println!(
        "generation {:?}, firmware {:?}",
        device.generation,
        device.firmware()
    );
    for book in device.list_books() {
        println!(
            "{} | {} | {:?} | {:?}% | {:?}",
            book.path, book.title, book.attribution, book.percent_read, book.last_read
        );
    }
    for a in device.read_annotations() {
        println!("{a:?}");
    }
}

#[test]
fn shelves_go_to_the_collections_file_after_a_backup() {
    let (root, device, book) = device();
    let backups = root.path().join("backups");
    let emma = "documents/Jane Austen/Emma - Jane Austen.mobi";
    let member = |collection: &str, path: &str| ryn_device::Membership {
        collection: collection.into(),
        content_id: path.into(),
    };
    assert_eq!(device.read_collections(), None);
    let report = device
        .write_collections(
            &[
                member("Science fiction", &book.path),
                member("Classics", emma),
                member("Favourites", &book.path),
            ],
            &[],
            &backups,
            Timestamp(1_795_000_000_000),
        )
        .unwrap();
    assert_eq!((report.added, report.removed), (3, 0));
    let file = device.mount.join("system/collections.json");
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    let sha1 = |text: &str| {
        use sha1::Digest;
        let digest = sha1::Sha1::digest(text.as_bytes());
        let hex = hex::encode(digest);
        format!("*{hex}")
    };
    assert_eq!(
        json["Science fiction@en-US"]["items"],
        serde_json::json!([sha1("/mnt/us/documents/Dune - Frank Herbert.mobi")])
    );
    assert_eq!(
        json["Classics@en-US"]["items"],
        serde_json::json!([sha1(
            "/mnt/us/documents/Jane Austen/Emma - Jane Austen.mobi"
        )])
    );
    let shelves: Vec<(String, String)> = device
        .read_collections()
        .unwrap()
        .into_iter()
        .map(|m| (m.collection, m.content_id))
        .collect();
    assert_eq!(shelves.len(), 3);

    let before = std::fs::read(&file).unwrap();
    let report = device
        .write_collections(
            &[],
            &[member("Favourites", &book.path)],
            &backups,
            Timestamp(1_795_000_100_000),
        )
        .unwrap();
    assert_eq!((report.added, report.removed), (0, 1));
    let copy = report.backup.join("system/collections.json");
    assert_eq!(std::fs::read(copy).unwrap(), before);
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(json["Favourites@en-US"]["items"], serde_json::json!([]));
    let names: Vec<String> = std::fs::read_dir(device.mount.join("system"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(names.iter().all(|n| !n.ends_with(".partial")), "{names:?}");
}

#[test]
fn a_damaged_collections_file_is_not_written() {
    let (root, device, book) = device();
    let file = device.mount.join("system/collections.json");
    std::fs::write(&file, b"[not a collections file").unwrap();
    let result = device.write_collections(
        &[ryn_device::Membership {
            collection: "A".into(),
            content_id: book.path.clone(),
        }],
        &[],
        &root.path().join("backups"),
        Timestamp(1),
    );
    assert!(result.is_err());
    assert_eq!(std::fs::read(&file).unwrap(), b"[not a collections file");
}

#[test]
fn a_kindle_that_opened_no_book_takes_no_collections() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    std::fs::create_dir_all(mount.join("documents")).unwrap();
    std::fs::create_dir_all(mount.join("system")).unwrap();
    let device = KindleDevice::at(&mount).unwrap();
    assert_eq!(device.generation, Generation::Unknown);
    let missing: Vec<DeviceFeature> = device.unavailable().iter().map(|u| u.feature).collect();
    assert!(missing.contains(&DeviceFeature::CollectionsToDevice));
}

#[test]
fn a_drive_whose_label_is_kindle_is_a_kindle_without_another_sign() {
    let root = tempfile::tempdir().unwrap();
    let drive = root.path().join("E");
    std::fs::create_dir_all(drive.join("documents")).unwrap();
    std::fs::create_dir_all(drive.join("system")).unwrap();
    let detect = |label: Option<&str>| {
        KindleDevice::of_volume(Mount {
            path: drive.clone(),
            label: label.map(str::to_owned),
        })
    };
    let device = detect(Some("KINDLE")).expect("the label names a Kindle");
    assert_eq!(device.mount, drive);
    assert_eq!(device.name, "KINDLE");
    assert_eq!(device.generation, Generation::Unknown);
    assert_eq!(detect(Some("USB")), None);
    assert_eq!(detect(None), None);
}

#[test]
fn the_books_are_the_files_that_the_kindle_indexes_as_books() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    std::fs::create_dir_all(mount.join("documents/calibre")).unwrap();
    std::fs::create_dir_all(mount.join("system")).unwrap();
    std::fs::write(
        mount.join("system/version.txt"),
        "Kindle 5.20.2.0.1 (495494 004)\n",
    )
    .unwrap();
    let books = [
        "a.mobi",
        "b.azw",
        "c.azw3",
        "d.kfx",
        "e.azw8",
        "f.yj",
        "g.prc",
        "h.azw1",
        "i.tpz",
        "j.pdf",
        "k.txt",
        "calibre/l.AZW3",
    ];
    let others = [
        "feed.pobi",
        "app.azw2",
        "book.epub",
        "letter.docx",
        "song.mp3",
    ];
    for name in books.iter().chain(others.iter()) {
        std::fs::write(mount.join("documents").join(name), b"x").unwrap();
    }
    let device = KindleDevice::at(&mount).unwrap();
    assert_eq!(device.book_count(), books.len() as u32);
}
