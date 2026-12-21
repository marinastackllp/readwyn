use std::fs;
use std::path::Path;

use ryn_api::Timestamp;

use crate::clippings::{self, ClipKind, Clipping};
#[cfg(unix)]
use crate::collections::path_item;
use crate::{Generation, KindleDevice};

/// A Kindle volume at `<root>/Kindle` with `documents/` and `system/`.
fn kindle(root: &Path) -> KindleDevice {
    let mount = root.join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    KindleDevice {
        mount,
        name: "Kindle".to_owned(),
        generation: Generation::Classic,
    }
}

#[cfg(unix)]
#[test]
fn the_temporary_file_of_a_write_follows_no_link() {
    let root = tempfile::tempdir().unwrap();
    let device = kindle(root.path());
    let file = device.mount.join("documents/Dune.mbp");
    fs::write(&file, b"old state").unwrap();
    let outside = root.path().join("outside.txt");
    fs::write(&outside, b"a file of the Mac").unwrap();
    std::os::unix::fs::symlink(&outside, device.mount.join("documents/.Dune.mbp.partial")).unwrap();

    let backup = root.path().join("backups/2026-11-03T09-30-00Z-kindle");
    let change = ryn_device::journal::FileChange {
        path: "documents/Dune.mbp".into(),
        temp: ryn_device::journal::temp_of("documents/Dune.mbp"),
        old: Some(b"old state".to_vec()),
        new: b"new state".to_vec(),
    };
    ryn_device::journal::write_files(&device.mount, &backup, &[change], |_, _| {
        Ok::<(), crate::KindleError>(())
    })
    .unwrap();

    assert_eq!(fs::read(&outside).unwrap(), b"a file of the Mac");
    assert_eq!(fs::read(&file).unwrap(), b"new state");
    assert_eq!(
        fs::read(backup.join("documents/Dune.mbp")).unwrap(),
        b"old state"
    );
    assert!(
        fs::symlink_metadata(device.mount.join("documents/.Dune.mbp.partial")).is_err(),
        "no temporary file stays"
    );
}

#[test]
fn a_write_of_progress_keeps_only_the_newest_kindle_backups() {
    let root = tempfile::tempdir().unwrap();
    let device = kindle(root.path());
    let backups = root.path().join("backups");
    let extra = 5;
    // Each old backup holds a file: a folder without a file is no backup.
    for minute in 0..ryn_device::backups::KEEP_BACKUPS + extra {
        let old = backups.join(format!("2026-10-01T10-{minute:02}-00Z-kindle"));
        fs::create_dir_all(old.join("documents")).unwrap();
        fs::write(old.join("documents/a.mbp"), b"an old position").unwrap();
    }
    // The backups of a Kobo are not the Kindle's to prune.
    for minute in 0..3 {
        fs::create_dir_all(backups.join(format!("2026-10-01T10-{minute:02}-00Z"))).unwrap();
    }

    device
        .write_progress(&[], &backups, Timestamp(1_795_000_000_000))
        .unwrap();

    let names: Vec<String> = fs::read_dir(&backups)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    let kindle_backups = names.iter().filter(|n| n.ends_with("-kindle")).count();
    assert_eq!(
        kindle_backups,
        ryn_device::backups::KEEP_BACKUPS,
        "{names:?}"
    );
    assert_eq!(
        names.len(),
        ryn_device::backups::KEEP_BACKUPS + 3,
        "{names:?}"
    );
    assert!(
        !names.contains(&"2026-10-01T10-00-00Z-kindle".to_owned()),
        "{names:?}"
    );
    assert!(
        names.contains(&"2026-10-01T10-00-00Z".to_owned()),
        "{names:?}"
    );
}

#[cfg(unix)]
#[test]
fn a_book_path_through_a_link_has_no_file_and_no_progress() {
    let root = tempfile::tempdir().unwrap();
    let device = kindle(root.path());
    let outside = root.path().join("Users/victim");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("Dune.mobi"), b"not a mobi book").unwrap();
    fs::write(outside.join("Dune.mbp"), b"not an mbp file").unwrap();
    std::os::unix::fs::symlink("../../Users", device.mount.join("documents/x")).unwrap();

    let key = "documents/x/victim/Dune.mobi";
    assert_eq!(device.file_of(key), None);
    assert_eq!(device.file_of("documents/./Dune.mobi"), None);
    let error = device.remove_book(key).unwrap_err().to_string();
    assert!(error.contains("symbolic link"), "{error}");
    assert!(outside.join("Dune.mobi").is_file());
    let reason = device.progress_target(key).unwrap_err();
    assert!(reason.contains("not on the Kindle"), "{reason}");
    assert_eq!(
        fs::read(outside.join("Dune.mbp")).unwrap(),
        b"not an mbp file"
    );
}

#[cfg(unix)]
#[test]
fn the_collections_file_and_its_books_follow_no_link() {
    let root = tempfile::tempdir().unwrap();
    let device = kindle(root.path());
    fs::write(device.mount.join("documents/Emma.azw"), b"not a mobi book").unwrap();
    let outside = root.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("Dune.mobi"), b"not a mobi book").unwrap();
    std::os::unix::fs::symlink(&outside, device.mount.join("documents/u")).unwrap();
    let json = format!(
        r#"{{"Classics@en-US":{{"items":["{}","{}"],"lastAccess":0}}}}"#,
        path_item("documents/Emma.azw"),
        path_item("documents/u/Dune.mobi"),
    );

    let file = device.mount.join("system/collections.json");
    fs::write(&file, &json).unwrap();
    let found = device.read_collections().unwrap();
    let paths: Vec<&str> = found.iter().map(|m| m.content_id.as_str()).collect();
    assert_eq!(paths, ["documents/Emma.azw"]);

    let linked = root.path().join("collections.json");
    fs::write(&linked, &json).unwrap();
    fs::remove_file(&file).unwrap();
    std::os::unix::fs::symlink(&linked, &file).unwrap();
    assert_eq!(device.read_collections(), None);
}

/// A classic Kindle without `system/collections.json`, whose volume holds a symbolic link
/// at the name of the temporary file of the collections write: the first write of the
/// collections changes no file of the Mac.
#[cfg(unix)]
#[test]
fn the_first_collections_write_follows_no_link_at_its_temporary_file() {
    let root = tempfile::tempdir().unwrap();
    let mac_file = root.path().join("thesis.txt");
    fs::write(&mac_file, b"my thesis, chapter 1").unwrap();
    let device = kindle(root.path());
    fs::write(device.mount.join("system/userannotlog"), b"").unwrap();
    fs::write(device.mount.join("documents/Dune.mobi"), b"not a mobi book").unwrap();
    std::os::unix::fs::symlink(
        &mac_file,
        device.mount.join("system/.collections.json.partial"),
    )
    .unwrap();

    let _ = device.write_collections(
        &[ryn_device::Membership {
            collection: "Science fiction".into(),
            content_id: "documents/Dune.mobi".into(),
        }],
        &[],
        &root.path().join("backups"),
        Timestamp(1_795_000_000_000),
    );

    assert_eq!(
        String::from_utf8_lossy(&fs::read(&mac_file).unwrap()),
        "my thesis, chapter 1",
        "the collections write followed the link `system/.collections.json.partial` of \
         the Kindle and overwrote a file of the Mac"
    );
}

fn highlight(at: u32, text: &str) -> Clipping {
    Clipping {
        title: "Dune".to_owned(),
        author: None,
        kind: ClipKind::Highlight,
        page: None,
        location: Some((at, at + 1)),
        added: None,
        text: text.to_owned(),
    }
}

#[test]
fn only_the_first_clippings_of_a_book_are_read() {
    let limit = 10_000;
    let clips: Vec<Clipping> = (0..limit as u32 + 5)
        .map(|i| highlight(i * 10, &format!("highlight {i}")))
        .collect();
    let refs: Vec<&Clipping> = clips.iter().collect();
    let found = clippings::annotations("documents/Dune.kfx", &refs);
    assert_eq!(found.len(), limit);
    assert_eq!(
        found.last().unwrap().text,
        format!("highlight {}", limit - 1)
    );
}

#[test]
fn an_extended_highlight_still_replaces_its_older_form() {
    let clips = [
        highlight(10, "the spice"),
        highlight(10, "the spice must flow"),
    ];
    let refs: Vec<&Clipping> = clips.iter().collect();
    let found = clippings::annotations("documents/Dune.kfx", &refs);
    let texts: Vec<&str> = found.iter().map(|a| a.text.as_str()).collect();
    assert_eq!(texts, ["the spice must flow"]);
}
