//! Every Kindle feature on a copy of the owner's Kindle image (`~/kindle/kindle.img`, a
//! classic Kindle of firmware 1 to 4), with a library made from the books on the image.
//! `docs/devices/kindle.md` gives the rules. The test is ignored: it runs only on request, with
//! the image mounted.
//!
//! - `RYN_IMAGE_MOUNT_ROOT`: the folder that holds the mounted volume (for example
//!   `/Volumes`). Without `RYN_IMAGE_WRITE`, the test reads only, so a read-only mount of
//!   the image on the host does.
//! - `RYN_IMAGE_WRITE=1`: also applies both directions, sends a book, and removes it.
//!   Only on a clone of the image in the test VM (`tools/readwyn-vm kindle
//!   ~/kindle/kindle.img`).
//!
//! `cargo test -p ryn-core --test checks kindle_image:: -- --ignored --nocapture`

#[path = "../support/mod.rs"]
mod support;

use std::path::{Path, PathBuf};

use ryn_api::calls::*;
use ryn_api::{
    BookId, DeviceFeature, DeviceKind, LeftOutKind, LibraryId, SyncChoices, SyncDirection,
    SyncField, SyncItem, SyncPreview,
};
use support::Env;

fn apply(env: &Env, lib: &LibraryId, preview: &SyncPreview) -> ryn_api::SyncReport {
    env.core
        .apply_device_sync(
            lib,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: Vec::new(),
            },
        )
        .unwrap()
}

fn books_on(mount: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![mount.join("documents")];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
            } else if name.ends_with(".mobi") || name.ends_with(".azw") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

fn copies(env: &Env, files: &[PathBuf]) -> Vec<PathBuf> {
    files
        .iter()
        .map(|f| {
            env.file(
                &f.file_name().unwrap().to_string_lossy(),
                &std::fs::read(f).unwrap(),
            )
        })
        .collect()
}

#[test]
#[ignore = "on request, the images of the owner: needs the Kindle image of the owner"]
fn every_feature_with_the_kindle_image() {
    let root = std::env::var_os("RYN_IMAGE_MOUNT_ROOT")
        .map(PathBuf::from)
        .expect("set RYN_IMAGE_MOUNT_ROOT");
    let write = std::env::var_os("RYN_IMAGE_WRITE").is_some();
    let mut env = Env::new();
    env.paths.mount_roots = vec![root.clone()];
    env.restart();

    let device = env
        .core
        .detect_devices()
        .unwrap()
        .into_iter()
        .find(|d| d.kind == DeviceKind::Kindle)
        .expect("a Kindle");
    let mount = device.mount_point.clone();
    println!(
        "Kindle at {}: art {:?}, model {:?}, firmware {:?}, {:?} books, {:?} bytes free",
        mount.display(),
        device.art,
        device.model,
        device.firmware,
        device.book_count,
        device.free_bytes
    );
    for u in &device.unavailable {
        println!("  not available: {} — {}", u.feature.label(), u.reason);
    }
    assert_eq!(device.art.as_deref(), Some("kindle-keyboard"));
    assert_eq!(device.model, None);
    assert_eq!(device.book_count, Some(5));
    let lacks: Vec<DeviceFeature> = device.unavailable.iter().map(|u| u.feature).collect();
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
        assert!(lacks.contains(&feature), "{feature:?}");
    }
    assert!(!lacks.contains(&DeviceFeature::CollectionsToDevice));

    let all = books_on(&mount);
    let (guide, books): (Vec<PathBuf>, Vec<PathBuf>) = all
        .into_iter()
        .partition(|p| p.to_string_lossy().contains("Kindle_Users_Guide"));
    assert_eq!(books.len(), 4);
    let lib = env.core.create_library("Kindle books").unwrap().id;
    let added = env.core.add_books(&lib, &copies(&env, &books)).unwrap();
    println!("added {:?}", added.added.len());

    // The books on the device, and the one that is not in the library (calibre's list
    // on the image gives the titles).
    let contents = env.core.device_books(&lib).unwrap();
    println!("in library: {:?}", contents.in_library);
    for b in &contents.not_in_library {
        println!("  only on the Kindle: {} · {}", b.title, sync_facts(b));
    }
    assert_eq!(contents.in_library.len(), 4);
    assert_eq!(contents.not_in_library.len(), 1);
    assert!(contents.not_in_library[0].title.contains("User"));

    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    for row in &preview.rows {
        println!("  {} · {:?}", row.book_title, row.item);
    }
    for row in &preview.left_out_rows {
        println!("  left out: {} · {}", row.book_title, row.reason);
    }
    let progress = preview
        .rows
        .iter()
        .filter(|r| {
            matches!(
                r.item,
                SyncItem::Field {
                    field: SyncField::Progress,
                    ..
                }
            )
        })
        .count();
    assert_eq!(progress, 4);
    assert!(preview.rows.iter().all(|r| matches!(
        r.item,
        SyncItem::Field {
            field: SyncField::Progress,
            ..
        }
    )));
    assert!(
        preview
            .left_out_rows
            .iter()
            .any(|r| r.kind == LeftOutKind::Book && r.book_title.contains("User"))
    );
    assert!(!mount.join(".readwyn").exists(), "a preview writes nothing");

    if !write {
        println!("RYN_IMAGE_WRITE is not set: the read-only checks passed.");
        return;
    }

    let report = apply(&env, &lib, &preview);
    println!("Device → Readwyn: {report:?}");
    let id = std::fs::read_to_string(mount.join(".readwyn/device-id")).unwrap();
    let key = format!("kindle:{}", id.trim());
    let known = env.core.known_devices().unwrap();
    assert_eq!(known.len(), 1);
    assert_eq!(known[0].key, key);
    println!("registered {key}");

    env.core.add_books(&lib, &copies(&env, &guide)).unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    let note = preview
        .rows
        .iter()
        .find(
            |r| matches!(&r.item, SyncItem::AddHighlight { version, .. } if version.note.is_some()),
        )
        .expect("the note of the user's guide");
    println!("note: {:?}", note.item);
    let guide_id = note.book;
    apply(&env, &lib, &preview);
    let detail = env.core.book(&lib, guide_id).unwrap();
    let annotation = detail
        .annotations
        .iter()
        .find(|a| a.note.is_some())
        .unwrap();
    println!(
        "stored: “{}” · note “{}” · anchor {:?} · page {:?}",
        annotation.text,
        annotation.note.as_deref().unwrap_or_default(),
        annotation
            .anchor
            .as_ref()
            .map(|a| (&a.chapter, a.start, a.end)),
        annotation.location
    );
    assert!(
        annotation
            .text
            .starts_with("Notes appear as superscripted numbers")
    );
    assert_eq!(annotation.source, "kindle");
    assert!(
        annotation.anchor.is_some(),
        "an anchor in the converted EPUB"
    );

    let book = contents.in_library[0];
    env.core.record_progress(&lib, book, 60.0).unwrap();
    env.core
        .set_shelf(&lib, book, "Readwyn test", true)
        .unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::ToDevice)
        .unwrap();
    for row in &preview.rows {
        println!("  to the Kindle: {} · {:?}", row.book_title, row.item);
    }
    assert!(preview.rows.iter().all(|r| matches!(
        r.item,
        SyncItem::Field {
            field: SyncField::Progress,
            ..
        } | SyncItem::AddShelf { .. }
    )));
    assert!(preview.notice.is_some(), "the restart notice");
    let report = apply(&env, &lib, &preview);
    let backup = report.backup.clone().expect("a backup of the files");
    assert_eq!(report.shelves_added, 1);
    let path = &env.core.device_files(&lib, book).unwrap()[0].path;
    let json = collections_of(&mount);
    println!("collections.json: {json}");
    assert_eq!(
        json["Readwyn test@en-US"]["items"],
        serde_json::json!([expected_item(&mount, path)])
    );
    println!("Readwyn → Device: {report:?}");
    let kindle = ryn_kindle::KindleDevice::at(&mount).unwrap();
    let title = env.core.book(&lib, book).unwrap().row.title;
    let on_kindle = kindle
        .list_books()
        .into_iter()
        .find(|b| b.title == title)
        .unwrap();
    println!("{title}: {:?}% on the Kindle", on_kindle.percent_read);
    assert_eq!(on_kindle.percent_read.map(|p| p.round()), Some(60.0));
    assert!(std::fs::read_dir(&backup).unwrap().next().is_some());
    assert_eq!(kindle.read_annotations().len(), 1);

    let mut spec = ryn_fixtures::books::BookSpec::new("A Sent Book", "Readwyn Test");
    spec.chapters = vec![
        vec!["The first chapter of the sent book.".into()],
        vec!["The second chapter, in another file.".into()],
    ];
    let epub = env.file("sent.epub", &ryn_fixtures::books::epub(&spec));
    let added = env.core.add_books(&lib, &[epub]).unwrap();
    let sent: BookId = added.added[0];
    let report = env.core.send_to_device(&lib, &[sent]).unwrap();
    println!("send: {report:?}");
    assert_eq!(report.copied, [sent]);
    let files = env.core.device_files(&lib, sent).unwrap();
    assert_eq!(files.len(), 1);
    println!("sent to {} ({} bytes)", files[0].path, files[0].size);
    let bytes = std::fs::read(mount.join(&files[0].path)).unwrap();
    let text = ryn_convert::mobi_text(&bytes).unwrap();
    assert!(String::from_utf8_lossy(&text.text).contains("second chapter"));
    env.core.remove_from_device(&lib, sent, &mount).unwrap();
    assert!(!mount.join(&files[0].path).exists());
    println!("removed {}", files[0].path);

    // Eject waits for a write to end, then ejects the volume. A disk of the test VM is not
    // removable: `diskutil eject` unmounts it and then reports a failure, so the test ejects
    // with `diskutil unmount` (`docs/platforms/vm-macos.md`, "Eject of an attached image"). On Linux the test
    // keeps the eject of the app: udisks unmounts the volume that `tools/readwyn-linux
    // kindle` mounted through it, and the power-off that a disk of the VM refuses does not
    // count (`ryn_device_sync::eject::udisks_eject`).
    if !cfg!(target_os = "linux") {
        env.core.set_ejector(Box::new(|mount| {
            let output = std::process::Command::new("/usr/sbin/diskutil")
                .arg("unmount")
                .arg(mount)
                .output()
                .map_err(|e| ryn_api::ApiError::other(e.to_string()))?;
            if output.status.success() {
                Ok(())
            } else {
                Err(ryn_api::ApiError::other(String::from_utf8_lossy(
                    &output.stderr,
                )))
            }
        }));
    }
    let held = mount.clone();
    let writer = std::thread::spawn(move || {
        let _write = ryn_device::facts::begin_write(&held);
        std::thread::sleep(std::time::Duration::from_secs(2));
    });
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert!(env.core.detect_devices().unwrap()[0].writing);
    let started = std::time::Instant::now();
    env.core.eject_device(&mount).unwrap();
    let waited = started.elapsed();
    writer.join().unwrap();
    println!("ejected after {:.1} s", waited.as_secs_f32());
    assert!(waited.as_millis() >= 1500, "eject waited for the write");
    assert!(!mount.exists(), "the volume is gone");
    println!("RYN_IMAGE_WRITE: every write check passed.");
}

fn collections_of(mount: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(mount.join("system/collections.json")).unwrap()).unwrap()
}

/// The ID of the book at `path` in the collections file (`docs/devices/kindle.md`): `#ASIN^EBOK`
/// for a book from the Kindle store, else `*` and the SHA-1 of the full path.
fn expected_item(mount: &Path, path: &str) -> String {
    use sha1::Digest;
    let header = ryn_kindle::header::read_header(&mount.join(path));
    if let Some(ryn_kindle::header::BookHeader {
        asin: Some(asin),
        cde_type: Some(kind),
        ..
    }) = header
        && kind == "EBOK"
    {
        return format!("#{asin}^EBOK");
    }
    let digest = sha1::Sha1::digest(format!("/mnt/us/{path}").as_bytes());
    let hex = hex::encode(digest);
    format!("*{hex}")
}

fn copy_folder(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("._") || name == ".Spotlight-V100" || name == ".fseventsd" {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            copy_folder(&path, &to.join(&name));
        } else {
            std::fs::copy(&path, to.join(&name)).unwrap();
        }
    }
}

/// Readwyn → Device writes the collections of the library's shelves into a copy of the
/// files of the owner's Kindle image. The image itself only gets read, so a read-only
/// mount on the host does (`RYN_IMAGE_MOUNT_ROOT`, as above).
///
/// `cargo test -p ryn-core --test checks kindle_image::shelves -- --ignored --nocapture`
#[test]
#[ignore = "on request, the images of the owner: needs the Kindle image of the owner"]
fn shelves_go_to_a_copy_of_the_kindle_image() {
    let root = std::env::var_os("RYN_IMAGE_MOUNT_ROOT")
        .map(PathBuf::from)
        .expect("set RYN_IMAGE_MOUNT_ROOT");
    let image = ryn_kindle::detect(&root)
        .into_iter()
        .next()
        .expect("a Kindle")
        .mount;
    let mut env = Env::new();
    let copies_root = env.dir.path().join("volumes");
    let mount = copies_root.join("Kindle");
    copy_folder(&image, &mount);
    assert!(!mount.join("system/collections.json").exists());
    env.paths.mount_roots = vec![copies_root];
    env.restart();

    let (_, books): (Vec<PathBuf>, Vec<PathBuf>) = books_on(&mount)
        .into_iter()
        .partition(|p| p.to_string_lossy().contains("Kindle_Users_Guide"));
    let lib = env.core.create_library("Kindle books").unwrap().id;
    env.core.add_books(&lib, &copies(&env, &books)).unwrap();
    let ids = env.core.device_books(&lib).unwrap().in_library;
    assert_eq!(ids.len(), 4);
    for id in &ids {
        env.core.set_shelf(&lib, *id, "Tamil", true).unwrap();
    }
    env.core
        .set_shelf(&lib, ids[0], "Favourites", true)
        .unwrap();
    let before: Vec<(PathBuf, Vec<u8>)> = books_on(&mount)
        .into_iter()
        .map(|p| {
            let bytes = std::fs::read(&p).unwrap();
            (p, bytes)
        })
        .collect();

    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::ToDevice)
        .unwrap();
    for row in &preview.rows {
        println!("  to the Kindle: {} · {:?}", row.book_title, row.item);
    }
    let shelves = preview
        .rows
        .iter()
        .filter(|r| matches!(r.item, SyncItem::AddShelf { .. }))
        .count();
    assert_eq!(shelves, 5);
    let notice = preview.notice.clone().expect("the restart notice");
    println!("notice: {} · {}", notice.title, notice.text);
    let report = apply(&env, &lib, &preview);
    println!("Readwyn → Device: {report:?}");
    assert_eq!(report.shelves_added, 5);
    assert!(report.notice.is_some());

    let json = collections_of(&mount);
    println!("collections.json: {json}");
    let mut tamil = Vec::new();
    for id in &ids {
        let path = env.core.device_files(&lib, *id).unwrap()[0].path.clone();
        tamil.push(expected_item(&mount, &path));
    }
    let mut found: Vec<String> = json["Tamil@en-US"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i.as_str().unwrap().to_owned())
        .collect();
    found.sort();
    tamil.sort();
    assert_eq!(found, tamil);
    let first = env.core.device_files(&lib, ids[0]).unwrap()[0].path.clone();
    assert_eq!(
        json["Favourites@en-US"]["items"],
        serde_json::json!([expected_item(&mount, &first)])
    );
    let kindle = ryn_kindle::KindleDevice::at(&mount).unwrap();
    assert_eq!(kindle.read_collections().unwrap().len(), 5);
    for (path, bytes) in before {
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "{}", path.display());
    }
    assert!(!image.join("system/collections.json").exists());
    println!("the collections of four books are in the copy of the image");
}

fn sync_facts(book: &ryn_api::DeviceBookInfo) -> String {
    format!(
        "{} · {:?} bytes · {:?}%",
        book.path, book.size, book.percent_read
    )
}
