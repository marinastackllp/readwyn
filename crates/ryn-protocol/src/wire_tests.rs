use super::*;

#[test]
fn a_frame_carries_a_header_and_a_body() {
    let mut bytes = Vec::new();
    write_frame(
        &mut bytes,
        &Call::PutFile {
            name: "a.epub".into(),
            dir: None,
            modified: None,
            folder: false,
        },
        b"PK\x03\x04",
    )
    .unwrap();
    write_frame(&mut bytes, &Call::Ping, &[]).unwrap();
    let mut reader = &bytes[..];
    let (call, body): (Call, Vec<u8>) = read_frame(&mut reader).unwrap();
    assert_eq!(
        call,
        Call::PutFile {
            name: "a.epub".into(),
            dir: None,
            modified: None,
            folder: false
        }
    );
    assert_eq!(body, b"PK\x03\x04");
    let (call, body): (Call, Vec<u8>) = read_frame(&mut reader).unwrap();
    assert_eq!(call, Call::Ping);
    assert!(body.is_empty());
    assert!(read_frame::<Call>(&mut reader).is_err());
}

#[test]
fn only_an_admin_manages_the_reader_apps() {
    for call in [
        Call::ReaderApps,
        Call::SetReaderAppSharing { on: true },
        Call::SetReaderAppPort { port: 7314 },
        Call::SetReaderAppNames {
            names: vec!["mac.home".into()],
        },
        Call::AddReaderApp {
            name: "Boox".into(),
            currently_reading: false,
        },
        Call::SetReaderAppCurrentlyReading {
            id: "a".into(),
            on: true,
        },
        Call::RemoveReaderApp { id: "a".into() },
    ] {
        assert_eq!(call.level(), Level::Admin, "{call:?}");
    }
}

fn ping_with_a_huge_body() -> Vec<u8> {
    let header = serde_json::to_vec(&Call::Ping).unwrap();
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&(header.len() as u32).to_be_bytes());
    bytes.extend_from_slice(&header);
    bytes.extend_from_slice(&0xFFFF_FFFFu64.to_be_bytes());
    bytes
}

#[test]
fn a_call_without_a_body_refuses_an_announced_body_before_it_comes() {
    // A reader that waited for the body would end with an EOF here.
    let bytes = ping_with_a_huge_body();
    for level in [Level::Guest, Level::Reading, Level::Admin] {
        let error = read_call_head(&mut &bytes[..], || level).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{level:?}");
    }
}

/// A header that is no call of this version is read with the length of its body, so the
/// server can answer it and read the next call.
#[test]
fn a_call_of_a_newer_version_is_unknown_and_leaves_its_body_in_the_stream() {
    for json in [
        &br#"{"call":"fly_to_the_moon"}"#[..],
        br#"{"call":"set_status","library":"l","book":1,"status":"on-the-moon"}"#,
    ] {
        let mut bytes = (json.len() as u32).to_be_bytes().to_vec();
        bytes.extend_from_slice(json);
        bytes.extend_from_slice(&3u64.to_be_bytes());
        bytes.extend_from_slice(b"abc");
        write_frame(&mut bytes, &Call::Ping, b"").unwrap();
        let mut stream = &bytes[..];
        let head = read_call_head(&mut stream, || Level::Guest).unwrap();
        assert_eq!(head, CallHead::Unknown { body: 3 });
        io::copy(&mut (&mut stream).take(3), &mut io::sink()).unwrap();
        let head = read_call_head(&mut stream, || Level::Guest).unwrap();
        assert_eq!(
            head,
            CallHead::Call {
                call: Box::new(Call::Ping),
                body: 0
            }
        );
    }
}

/// A header that is no JSON comes from no app of any version: it ends the connection.
#[test]
fn a_header_that_is_no_json_is_an_error() {
    let json = b"not json";
    let mut bytes = (json.len() as u32).to_be_bytes().to_vec();
    bytes.extend_from_slice(json);
    bytes.extend_from_slice(&0u64.to_be_bytes());
    let error = read_call_head(&mut &bytes[..], || Level::Guest).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}

#[test]
fn a_put_file_leaves_its_body_in_the_stream() {
    let put = Call::PutFile {
        name: "a.epub".into(),
        dir: None,
        modified: None,
        folder: false,
    };
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &put, b"PK").unwrap();
    // At every level: the server checks the level, and writes the body into its
    // file or lets it go to nothing.
    for level in [Level::Guest, Level::Reading, Level::Admin] {
        let mut stream = &bytes[..];
        let head = read_call_head(&mut stream, || level).unwrap();
        assert_eq!(
            head,
            CallHead::Call {
                call: Box::new(put.clone()),
                body: 2
            }
        );
        assert_eq!(stream, b"PK", "{level:?}");
    }
}

#[test]
fn a_body_over_the_limit_is_refused() {
    let header = serde_json::to_vec(&Call::PutFile {
        name: "a.epub".into(),
        dir: None,
        modified: None,
        folder: false,
    })
    .unwrap();
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&(header.len() as u32).to_be_bytes());
    bytes.extend_from_slice(&header);
    bytes.extend_from_slice(&(MAX_BODY + 1).to_be_bytes());
    let error = read_call_head(&mut &bytes[..], || Level::Admin).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}

#[test]
fn the_level_is_asked_when_the_call_starts() {
    // Nothing comes: the level is not asked, as a connection that waits for its next
    // call must not keep the level of the time before the wait.
    let mut asked = false;
    let error = read_call_head(&mut &b""[..], || {
        asked = true;
        Level::Guest
    })
    .unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
    assert!(!asked);
}

fn a_call_of(len: usize) -> Vec<u8> {
    let note = "a".repeat(len - serde_json::to_vec(&note_call("")).unwrap().len());
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &note_call(&note), b"").unwrap();
    assert_eq!(bytes.len(), 4 + len + 8);
    bytes
}

fn note_call(text: &str) -> Call {
    Call::SetReview {
        library: LibraryId("l".into()),
        book: BookId(1),
        review: Some(text.into()),
    }
}

#[test]
fn a_call_below_admin_has_a_smaller_header_limit() {
    let bytes = a_call_of(MAX_CALL_HEADER as usize + 1);
    let mut stream = &bytes[..];
    let head = read_call_head(&mut stream, || Level::Reading).unwrap();
    assert_eq!(
        head,
        CallHead::TooLarge {
            level: Level::Reading,
            len: MAX_CALL_HEADER + 1,
        }
    );
    // Only the length was read: the rest goes to nothing after the answer.
    assert_eq!(stream.len(), bytes.len() - 4);
    skip_call(&mut stream, MAX_CALL_HEADER + 1).unwrap();
    assert!(stream.is_empty());
    let head = read_call_head(&mut &bytes[..], || Level::Admin).unwrap();
    assert!(matches!(head, CallHead::Call { body: 0, .. }), "{head:?}");
    let terms: Vec<String> = (0..200_000).map(|i| format!("word{i}")).collect();
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &Call::WordsSaved { terms }, b"").unwrap();
    assert!(bytes.len() < MAX_CALL_HEADER as usize);
    let head = read_call_head(&mut &bytes[..], || Level::Guest).unwrap();
    assert!(matches!(head, CallHead::Call { body: 0, .. }), "{head:?}");
}

#[test]
fn a_header_over_the_limit_with_a_body_is_refused() {
    let mut bytes = a_call_of(MAX_CALL_HEADER as usize + 1);
    let at = bytes.len() - 8;
    bytes[at..].copy_from_slice(&5u64.to_be_bytes());
    bytes.extend_from_slice(b"12345");
    let mut stream = &bytes[..];
    let head = read_call_head(&mut stream, || Level::Guest).unwrap();
    assert!(matches!(head, CallHead::TooLarge { .. }), "{head:?}");
    let error = skip_call(&mut stream, MAX_CALL_HEADER + 1).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    let cut = &a_call_of(MAX_CALL_HEADER as usize + 1)[..100];
    let mut stream = cut;
    let head = read_call_head(&mut stream, || Level::Guest).unwrap();
    assert!(matches!(head, CallHead::TooLarge { .. }), "{head:?}");
    let error = skip_call(&mut stream, MAX_CALL_HEADER + 1).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
    let bytes = (MAX_HEADER + 1).to_be_bytes();
    let error = read_call_head(&mut &bytes[..], || Level::Admin).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}

#[test]
fn only_an_admin_finds_better_covers() {
    for call in [
        Call::StartFindCovers {
            library: LibraryId("l".into()),
            books: vec![BookId(1)],
        },
        Call::FoundCovers { job: JobId(1) },
        Call::ApplyFoundCovers {
            job: JobId(1),
            books: vec![BookId(1)],
        },
    ] {
        assert_eq!(call.level(), Level::Admin, "{call:?}");
    }
}

#[test]
fn only_an_admin_merges_and_splits_books() {
    let library = LibraryId("main".into());
    for call in [
        Call::MergeBooks {
            library: library.clone(),
            request: ryn_api::MergeRequest {
                books: vec![BookId(1), BookId(2)],
                title: "A & B".into(),
                authors: Vec::new(),
                series: None,
                cover: None,
                cover_pages: true,
                remove_books: false,
            },
        },
        Call::SplitOutline {
            library: library.clone(),
            book: BookId(1),
        },
        Call::SplitBook {
            library,
            request: ryn_api::SplitRequest {
                book: BookId(1),
                parts: Vec::new(),
                remove_book: false,
            },
        },
    ] {
        assert_eq!(call.level(), Level::Admin, "{call:?}");
    }
}

#[test]
fn library_health_is_seen_at_read_and_changed_at_admin() {
    let library = LibraryId("l".into());
    let check = ryn_api::health::Check::Case;
    for call in [
        Call::LibraryHealth {
            library: library.clone(),
        },
        Call::HealthFindings {
            library: library.clone(),
            check,
        },
        Call::DuplicateGroups {
            library: library.clone(),
            book: BookId(1),
        },
        Call::MergePlan {
            library: library.clone(),
            keep: BookId(1),
            others: vec![BookId(2)],
        },
        Call::PreviewFix {
            library: library.clone(),
            request: ryn_api::health::FixRequest::Case { book: None },
        },
    ] {
        assert_eq!(call.level(), Level::Reading, "{call:?}");
    }
    for call in [
        Call::CheckLibraryFiles {
            library: library.clone(),
        },
        Call::SetNotDuplicates {
            library: library.clone(),
            books: vec![BookId(1), BookId(2)],
        },
        Call::UndoNotDuplicates {
            library: library.clone(),
            books: vec![BookId(1), BookId(2)],
        },
        Call::MergeDuplicates {
            library: library.clone(),
            merge: ryn_api::health::BookMerge {
                keep: BookId(1),
                others: vec![BookId(2)],
                files: Vec::new(),
            },
        },
        Call::IgnoreFinding {
            library: library.clone(),
            book: BookId(1),
            check,
            ignored: true,
        },
        Call::FetchTallerCover {
            library: library.clone(),
            book: BookId(1),
        },
        Call::ApplyFix {
            library: library.clone(),
            changes: Vec::new(),
        },
        Call::SetHealthFields { fields: Vec::new() },
        Call::AddReviewed {
            library: library.clone(),
            choices: Vec::new(),
        },
        Call::StartHealthFetch {
            library,
            check: ryn_api::health::Check::MissingDetails,
        },
        Call::FoundDetails { job: JobId(1) },
        Call::ApplyFoundDetails {
            job: JobId(1),
            picks: Vec::new(),
        },
    ] {
        assert_eq!(call.level(), Level::Admin, "{call:?}");
    }
}

#[test]
fn a_cut_frame_is_an_error() {
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &Call::Ping, b"12345").unwrap();
    bytes.truncate(bytes.len() - 2);
    let error = read_frame::<Call>(&mut &bytes[..]).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
}

#[test]
fn a_body_limit_refuses_a_longer_body_before_it_comes() {
    // The frame announces 4 GiB - 1 and sends none of it: a reader that waited for
    // the body would end with an EOF.
    let bytes = ping_with_a_huge_body();
    let error = read_frame_with_body_limit::<Call>(&mut &bytes[..], 32 << 20).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &Call::Ping, b"12345").unwrap();
    let (call, body) = read_frame_with_body_limit::<Call>(&mut &bytes[..], 5).unwrap();
    assert_eq!((call, body), (Call::Ping, b"12345".to_vec()));
    let error = read_frame_with_body_limit::<Call>(&mut &bytes[..], 4).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    let (call, _) = read_frame_with_body_limit::<Call>(&mut &bytes[..], u64::MAX).unwrap();
    assert_eq!(call, Call::Ping);
}

#[test]
fn a_call_names_itself() {
    let json = serde_json::to_value(Call::Book {
        library: LibraryId("l".into()),
        book: BookId(3),
    })
    .unwrap();
    assert_eq!(
        json,
        serde_json::json!({"call": "book", "library": "l", "book": 3})
    );
}

#[test]
fn reading_changes_need_the_reading_level_and_book_changes_admin() {
    let library = LibraryId("l".into());
    let read = Call::OpenReader {
        library: library.clone(),
        book: BookId(1),
        private: false,
    };
    let comic = Call::OpenComic {
        library: library.clone(),
        book: BookId(1),
        private: false,
    };
    assert_eq!(comic.level(), Level::Guest);
    let page = Call::ComicPage {
        library: library.clone(),
        book: BookId(1),
        index: 3,
    };
    assert_eq!(page.level(), Level::Guest);
    let progress = Call::RecordProgress {
        library: library.clone(),
        book: BookId(1),
        percent: 5.0,
    };
    let add = Call::AddBooks {
        library,
        files: Vec::new(),
    };
    assert_eq!(read.level(), Level::Guest);
    assert_eq!(progress.level(), Level::Reading);
    assert_eq!(
        Call::SearchHighlights {
            library: LibraryId("l".into()),
            query: "x".into(),
        }
        .level(),
        Level::Guest
    );
    assert_eq!(
        Call::SetReviewSpoilers {
            library: LibraryId("l".into()),
            book: BookId(1),
            spoilers: true,
        }
        .level(),
        Level::Reading
    );
    assert_eq!(add.level(), Level::Admin);
    let stats = ryn_api::StatsQuery {
        scope: ryn_api::StatsScope::All,
        range: ryn_api::StatsRange::Month,
        day: None,
        zone: None,
        years_of: None,
    };
    assert_eq!(
        Call::ReadingStats {
            query: stats.clone()
        }
        .level(),
        Level::Reading,
        "stats are reading data: a Guest does not see them"
    );
    assert_eq!(
        Call::YearReview {
            query: stats,
            year: 2026
        }
        .level(),
        Level::Reading
    );
    assert_eq!(
        Call::NewPairingCode {
            level: Level::Guest
        }
        .level(),
        Level::Admin
    );
    assert_eq!(
        Call::KnownDevices.level(),
        Level::Guest,
        "the devices of the libraries are read data"
    );
    assert_eq!(
        Call::Library3dBooks {
            library: LibraryId("l".into()),
        }
        .level(),
        Level::Guest,
        "the 3D library is read data; a Guest gets no reading values"
    );
    assert_eq!(
        Call::Library3dCover {
            library: LibraryId("l".into()),
            book: BookId(1),
        }
        .level(),
        Level::Guest,
        "the cover of a book that the user takes out has the level of the 3D library"
    );
    assert_eq!(
        Call::Library3dSpines {
            library: LibraryId("l".into()),
            books: vec![BookId(1)],
        }
        .level(),
        Level::Guest,
        "the spine images have the level of the 3D library"
    );
    assert_eq!(
        Call::SpineImage {
            library: LibraryId("l".into()),
            book: BookId(1),
            source: ryn_api::SpineSource::BookFile,
        }
        .level(),
        Level::Admin,
        "a new spine image is a part of the edit, as a cover"
    );
    assert_eq!(
        Call::RemoveFromDevice {
            library: LibraryId("l".into()),
            book: BookId(1),
            device: PathBuf::from("/Volumes/KOBOeReader"),
        }
        .level(),
        Level::Reading
    );
    assert_eq!(
        Call::RenameDevice {
            key: "kobo:x".into(),
            name: None
        }
        .level(),
        Level::Reading
    );
    assert_eq!(
        Call::ForgetDevice {
            key: "kobo:x".into()
        }
        .level(),
        Level::Admin
    );
    assert_eq!(
        Call::DisconnectService {
            service: "goodreads".into()
        }
        .level(),
        Level::Admin
    );
    assert!(Call::StopServer.local_only());
    assert!(Call::StopCommandHost { pid: 7 }.local_only());
    assert_eq!(Call::StopCommandHost { pid: 7 }.level(), Level::Admin);
    // A reset of a file that does not parse is for this computer only.
    let reset = Call::ResetDamagedFile {
        file: ryn_api::DamagedFile::ServerKey,
    };
    assert!(reset.local_only());
    assert_eq!(reset.level(), Level::Admin);
    assert!(!Call::Libraries.local_only());
}

#[test]
fn every_paired_mac_can_ask_for_access_and_only_an_admin_answers() {
    assert_eq!(Call::Standing.level(), Level::Guest);
    assert_eq!(
        Call::AskForLevel {
            level: Level::Admin
        }
        .level(),
        Level::Guest
    );
    assert_eq!(
        Call::AnswerAccessRequest {
            id: "b".into(),
            allow: true,
            level: Level::Admin,
            at: ryn_api::Timestamp(1),
        }
        .level(),
        Level::Admin
    );
}

/// A status of a newer server reads as [`MacStatus::Other`]: the greeting reads, and the
/// app says what to do. `Hello` and `Greeting` hold no other enum: `platform` is text.
#[test]
fn a_greeting_with_a_status_of_a_newer_version_reads() {
    let greeting: Greeting = serde_json::from_value(serde_json::json!({
        "protocol": PROTOCOL,
        "server_id": "s",
        "server_name": "Other Mac",
        "status": "on-hold",
        "local": false,
        "version": "9.0.0",
        "platform": "plan9",
        "headless": false,
    }))
    .unwrap();
    assert_eq!(greeting.status, MacStatus::Other);
    for status in [
        MacStatus::Paired,
        MacStatus::Unknown,
        MacStatus::Waiting,
        MacStatus::Denied,
        MacStatus::Removed,
    ] {
        let json = serde_json::to_value(status).unwrap();
        assert_eq!(serde_json::from_value::<MacStatus>(json).unwrap(), status);
    }
}
