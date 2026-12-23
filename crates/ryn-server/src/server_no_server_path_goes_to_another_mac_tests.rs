use super::server_upload_space_and_cleanup_tests::{call, pair, server_with};
use super::*;
use ryn_api::{BookId, LibraryId, SyncChoices, SyncDirection};
use ryn_core::config::Paths;

fn with_a_book(dir: &Path) -> (Arc<Server>, LibraryId) {
    let mut paths = Paths::for_home(&dir.join("home"));
    paths.mount_roots = vec![dir.join("Volumes")];
    let server = server_with(paths);
    let library = server.core.create_library("Home").unwrap().id;
    let mount = dir.join("Volumes").join("KOBOeReader");
    ryn_fixtures::kobo::write_device(&mount, &[]);
    let preview = server
        .core
        .preview_sync_with(
            &library,
            &mount,
            SyncDirection::FromDevice,
            &Default::default(),
        )
        .unwrap();
    let choices = SyncChoices {
        merge: true,
        unchecked: Vec::new(),
    };
    server
        .core
        .apply_device_sync(&library, preview.id, &choices)
        .unwrap();
    assert!(
        server
            .core
            .known_devices()
            .unwrap()
            .iter()
            .any(|device| device.connected.is_some()),
        "the Kobo is not connected"
    );
    let mut spec = ryn_fixtures::books::showcase("The House", "An Author");
    spec.cover = Some(ryn_fixtures::books::cover_jpeg(
        [200, 40, 40],
        [40, 40, 200],
    ));
    let file = dir.join("The House.epub");
    fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    server.core.add_books(&library, &[file]).unwrap();
    (server, library)
}

fn forms(path: &Path) -> Vec<String> {
    let mut paths = vec![path.to_owned()];
    paths.extend(fs::canonicalize(path).ok());
    let mut forms = Vec::new();
    for path in paths {
        let text = path.to_string_lossy().into_owned();
        let json = serde_json::to_string(&text).unwrap();
        forms.push(json.trim_matches('"').to_owned());
        forms.push(text);
    }
    forms
}

fn hidden(server: &Server) -> Vec<String> {
    let paths = server.core.paths();
    let mut folders = vec![
        paths.cache_root.clone(),
        paths.home.clone(),
        paths.app_support.clone(),
        paths.libraries_root.clone(),
        server.uploads.clone(),
        server.uploads_of("mac-c"),
        std::env::temp_dir(),
    ];
    folders.extend(paths.mount_roots.iter().cloned());
    folders.extend(
        server
            .core
            .libraries()
            .unwrap()
            .into_iter()
            .map(|library| library.data_folder),
    );
    folders.iter().flat_map(|folder| forms(folder)).collect()
}

fn table_calls(library: &LibraryId) -> Vec<Call> {
    let mut calls: Vec<Call> = include_str!("../tests/call_table.txt")
        .lines()
        .filter_map(|line| line.splitn(3, ' ').nth(2))
        .map(|json| {
            let json = json
                .replace(r#""library":"l""#, &format!(r#""library":"{}""#, library.0))
                .replace(r#"["l"]"#, &format!(r#"["{}"]"#, library.0));
            serde_json::from_str(&json).unwrap()
        })
        .filter(|call: &Call| !call.local_only())
        .collect();
    calls.sort_by_key(|call| matches!(call, Call::DeleteLibrary { .. }));
    calls
}

fn book_calls(library: &LibraryId, book: BookId) -> Vec<Call> {
    let library = library.clone();
    vec![
        Call::ListBooks {
            library: library.clone(),
            query: Default::default(),
        },
        Call::Book {
            library: library.clone(),
            book,
        },
        Call::Library3dBooks {
            library: library.clone(),
        },
        Call::BookFile {
            library: library.clone(),
            book,
        },
        Call::OpenReader {
            library: library.clone(),
            book,
            private: false,
        },
        Call::LibraryHealth {
            library: library.clone(),
        },
    ]
}

fn reply_text(reply: &Reply) -> String {
    match reply {
        Reply::Ok(value) => value.to_string(),
        Reply::Err(error) => serde_json::to_string(error).unwrap(),
    }
}

fn first_book(server: &Server, library: &LibraryId) -> BookId {
    server
        .core
        .list_books(library, &Default::default())
        .unwrap()
        .first()
        .unwrap()
        .id
}

fn assert_no_server_path(level: Level) {
    let dir = tempfile::tempdir().unwrap();
    let (server, library) = with_a_book(dir.path());
    let book = first_book(&server, &library);
    let mac = pair(&server, level);
    let hidden = hidden(&server);
    let mut calls = book_calls(&library, book);
    calls.extend(table_calls(&library));
    let mut checked = 0;
    for call_made in calls {
        let shown = format!("{call_made:?}");
        let keeps_folder = level == Level::Admin
            && matches!(
                call_made,
                Call::Libraries | Call::CreateLibrary { .. } | Call::RenameLibrary { .. }
            );
        let reply = call(&server, &mac, call_made, &[]);
        if keeps_folder {
            continue;
        }
        let text = reply_text(&reply);
        for path in &hidden {
            assert!(
                !text.contains(path.as_str()),
                "{level:?}: the reply of {shown} holds {path}: {text}"
            );
        }
        checked += 1;
    }
    assert!(checked > 140, "{checked}");
}

#[test]
fn sec_no_reply_to_a_guest_mac_holds_a_path_of_the_server() {
    assert_no_server_path(Level::Guest);
}

#[test]
fn sec_no_reply_to_a_mac_of_the_level_read_holds_a_path_of_the_server() {
    assert_no_server_path(Level::Reading);
}

#[test]
fn sec_no_reply_to_an_admin_mac_holds_a_path_of_the_server() {
    assert_no_server_path(Level::Admin);
}

fn thumb_of_row(server: &Arc<Server>, mac: &Session, library: &LibraryId) -> PathBuf {
    let list = Call::ListBooks {
        library: library.clone(),
        query: Default::default(),
    };
    let Reply::Ok(rows) = call(server, mac, list, &[]) else {
        panic!("no rows");
    };
    let thumb = rows
        .as_array()
        .unwrap()
        .iter()
        .find_map(|row| row["thumb_path"].as_str())
        .unwrap_or_else(|| panic!("no thumbnail: {rows}"));
    PathBuf::from(thumb)
}

#[test]
fn a_mac_gets_a_file_by_the_name_in_a_reply() {
    let dir = tempfile::tempdir().unwrap();
    let (server, library) = with_a_book(dir.path());
    let mac = pair(&server, Level::Guest);
    let thumb = thumb_of_row(&server, &mac, &library);
    assert!(thumb.is_relative(), "{}", thumb.display());
    let get = Call::GetFile { path: thumb };
    let (reply, body) = server.answer(&mac, get, &mut std::io::empty(), 0);
    assert!(matches!(reply, RawReply::Ok(_)), "{reply:?}");
    assert!(body.is_some_and(|body| body.len > 0));
}

#[test]
fn sec_a_mac_gets_no_file_by_a_name_that_leaves_its_root() {
    let dir = tempfile::tempdir().unwrap();
    let (server, library) = with_a_book(dir.path());
    let mac = pair(&server, Level::Admin);
    let thumb = thumb_of_row(&server, &mac, &library);
    let blob = server
        .core
        .list_books(&library, &Default::default())
        .unwrap()[0]
        .cover_path
        .clone()
        .unwrap();
    let names = [
        blob,
        thumb.join("..").join("..").join(".."),
        PathBuf::from(format!("library/{}/../../x", library.0)),
        PathBuf::from("uploads/../../../etc/hosts"),
        PathBuf::from("/etc/hosts"),
    ];
    for name in names {
        let shown = name.display().to_string();
        let get = Call::GetFile { path: name };
        let (reply, _) = server.answer(&mac, get, &mut std::io::empty(), 0);
        match reply {
            RawReply::Err(error) => {
                assert_eq!(error.kind, ryn_api::ErrorKind::Forbidden, "{shown}")
            }
            RawReply::Ok(_) => panic!("{shown} gave a file"),
        }
    }
}

fn found_cover(server: &Server) -> PathBuf {
    let folder = ryn_core::better_covers::found_folder(&server.core.paths().cache_root);
    fs::create_dir_all(&folder).unwrap();
    let file = folder.join("aa.jpg");
    fs::write(&file, b"the image").unwrap();
    let change = ryn_api::CoverChange {
        book: BookId(1),
        title: "The House".into(),
        authors: Vec::new(),
        current: None,
        current_size: None,
        found: file,
        found_size: ryn_api::CoverSize {
            width: 600,
            height: 900,
        },
        source: "google".into(),
        source_name: "Google Books".into(),
    };
    let value = serde_json::value::to_raw_value(&change).unwrap();
    let libraries = server.core.libraries().unwrap();
    let wire = server.wire_names("mac-b", &libraries).value_to_wire(value);
    let change: ryn_api::CoverChange = serde_json::from_str(wire.get()).unwrap();
    assert!(change.found.is_relative(), "{}", change.found.display());
    change.found
}

#[test]
fn an_admin_mac_gets_a_found_cover_by_the_name_in_a_reply() {
    let dir = tempfile::tempdir().unwrap();
    let (server, _) = with_a_book(dir.path());
    let mac = pair(&server, Level::Admin);
    let get = Call::GetFile {
        path: found_cover(&server),
    };
    let (reply, body) = server.answer(&mac, get, &mut std::io::empty(), 0);
    assert!(matches!(reply, RawReply::Ok(_)), "{reply:?}");
    let mut bytes = Vec::new();
    body.unwrap().file.read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes, b"the image");
}

#[test]
fn sec_a_mac_below_admin_gets_no_found_cover() {
    let dir = tempfile::tempdir().unwrap();
    let (server, _) = with_a_book(dir.path());
    let mac = pair(&server, Level::Reading);
    let get = Call::GetFile {
        path: found_cover(&server),
    };
    match call(&server, &mac, get, &[]) {
        Reply::Err(error) => assert_eq!(error.kind, ryn_api::ErrorKind::Forbidden),
        other => panic!("a Mac of the level Read got a found cover: {other:?}"),
    }
}
