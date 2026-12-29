use super::server_upload_space_and_cleanup_tests::{call, on_disk, pair, server};
use super::*;

fn add_from_another_mac(name: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Admin);
    let library = server.core.libraries().unwrap().remove(0).id;
    let book = ryn_fixtures::books::epub(&ryn_fixtures::books::BookSpec::new("", "An Author"));
    let put = Call::PutFile {
        name: name.into(),
        dir: None,
        modified: None,
        folder: false,
    };
    let path: PathBuf = match call(&server, &session, put, &book) {
        Reply::Ok(value) => serde_json::from_value(value).unwrap(),
        other => panic!("{name} was not stored: {other:?}"),
    };
    assert_eq!(fs::read(on_disk(&server, &path)).unwrap(), book);
    let add = Call::AddBooks {
        library: library.clone(),
        files: vec![path],
    };
    let report: ryn_api::AddReport = match call(&server, &session, add, &[]) {
        Reply::Ok(value) => serde_json::from_value(value).unwrap(),
        other => panic!("{other:?}"),
    };
    assert_eq!(report.failed, []);
    server
        .core
        .book(&library, report.added[0])
        .unwrap()
        .row
        .title
}

#[test]
fn a_book_with_a_name_that_is_too_long_for_the_server_is_added() {
    let title = add_from_another_mac(&format!("{}.epub", "猫".repeat(100)));
    assert!(title.starts_with(&"猫".repeat(60)), "{title}");
}

#[test]
fn a_book_with_a_character_that_windows_refuses_is_added() {
    let title = add_from_another_mac("What If? Part: 2.epub");
    if cfg!(windows) {
        assert_eq!(title, "What If Part 2");
    } else {
        assert_eq!(title, "What If? Part: 2");
    }
}

#[test]
fn a_server_on_windows_stores_a_file_under_a_name_that_windows_holds() {
    for (name, stored) in [
        ("What If?.epub", "What If.epub"),
        ("Dune: Part 2.kepub.epub", "Dune Part 2.kepub.epub"),
        ("a\\..\\b.epub", "a .. b.epub"),
        ("CON.epub", "CON_.epub"),
        ("Dr. No", "Dr. No"),
        ("???.epub", "Untitled.epub"),
    ] {
        assert_eq!(name_on_disk(name, true), stored, "{name}");
        assert!(ryn_device::files::windows_holds(stored), "{stored}");
        assert_eq!(name_on_disk(name, false), name);
    }
}

#[test]
fn a_long_name_keeps_its_extension_and_fits() {
    let long = "a".repeat(300);
    for (name, extension) in [
        (format!("{long}.epub"), ".epub"),
        (format!("Mr. {long}"), ""),
    ] {
        for windows in [false, true] {
            let stored = name_on_disk(&name, windows);
            assert!(stored.len() <= MAX_UPLOAD_NAME_PART, "{stored}");
            assert!(stored.ends_with(extension), "{stored}");
        }
    }
}

#[test]
fn a_name_in_a_folder_that_is_too_long_is_refused_as_too_long() {
    let long = "本".repeat(90);
    let whole = ["a"; 600].join("/");
    for (name, shown) in [
        (format!("Author/{long}.epub"), format!("{long}.epub")),
        (whole, format!("{}\u{2026}", "a/".repeat(50))),
    ] {
        let error = upload_path(Path::new("uploads"), &name, Some("f1")).unwrap_err();
        assert_eq!(
            error.message,
            format!(
                "The file name “{shown}” is too long. Give the file a shorter name, then try again."
            )
        );
    }
}

#[test]
fn sec_a_name_that_leaves_its_folder_is_refused_also_without_a_folder() {
    for name in ["..", "../a.epub", "/etc/a.epub", "a/../b.epub", "a\0?.epub"] {
        let path = upload_path(Path::new("uploads"), name, None);
        assert!(path.is_err(), "{name:?} gave {path:?}");
    }
}
