use super::*;

const REGULAR: &[u8] = include_bytes!("../../ryn-ui/assets/fonts/Lexend-Regular.ttf");

/// A copy of a bundled font under the family name `family`. The family has as many
/// characters as "Lexend" in each record of the `name` table: the UTF-16 records and the
/// Mac Roman records. The app checks each name of each record against its own families
/// (`ryn_formats::font::reserved_family`).
pub(super) fn renamed(family: &str) -> Vec<u8> {
    assert_eq!(family.len(), "Lexend".len());
    let mut font = REGULAR.to_vec();
    let utf16 =
        |text: &str| -> Vec<u8> { text.encode_utf16().flat_map(u16::to_be_bytes).collect() };
    let forms = [
        (utf16("Lexend"), utf16(family)),
        (b"Lexend".to_vec(), family.as_bytes().to_vec()),
    ];
    for (from, to) in forms {
        let mut at = 0;
        while let Some(found) = font[at..].windows(from.len()).position(|w| w == from) {
            font[at + found..at + found + to.len()].copy_from_slice(&to);
            at += found + to.len();
        }
    }
    font
}

/// An add never makes the app folder again: a folder that went away gives
/// `fault-folder-gone`, and nothing is made (`docs/storage.md`, "A folder that is gone").
#[test]
fn an_add_in_an_app_folder_that_is_gone_fails_and_makes_no_folder() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let file = dir.path().join("Booker.ttf");
    fs::write(&file, renamed("Booker")).unwrap();
    let error = add(&paths, &file).unwrap_err();
    assert_eq!(error.message, Fault::FolderGone.message());
    assert!(!paths.app_support.exists());
}

/// A font file of the user that is gone gives the message of the fault.
#[test]
fn a_font_file_that_is_gone_gives_the_message_of_the_fault() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    fs::create_dir_all(&paths.app_support).unwrap();
    let error = add(&paths, &dir.path().join("gone.ttf")).unwrap_err();
    assert_eq!(error.message, Fault::FileGone.message());
    assert!(!paths.fonts_dir().exists());
}

/// A face file that does not read stops the removal with the message of the fault: the step
/// does not say that it worked while the face stays.
#[cfg(unix)]
#[test]
fn a_face_that_does_not_read_stops_the_removal() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    fs::create_dir_all(&paths.app_support).unwrap();
    let file = dir.path().join("Booker.ttf");
    fs::write(&file, renamed("Booker")).unwrap();
    let font = add(&paths, &file).unwrap();
    let faces = face_files(&paths).unwrap();
    assert_eq!(faces.len(), 1);
    fs::set_permissions(&faces[0], fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&faces[0]).is_ok() {
        // The superuser reads every file: the check needs a normal user.
        ryn_test_rules::skip("the test runs as the superuser, who reads every file");
        return;
    }
    let error = remove(&paths, font.id).unwrap_err();
    assert_eq!(error.message, Fault::NoAccess.message());
    fs::set_permissions(&faces[0], fs::Permissions::from_mode(0o600)).unwrap();
    remove(&paths, font.id).unwrap();
    assert!(face_files(&paths).unwrap().is_empty());
}

/// Another copy of the app can remove a face file between the listing of the folder and its
/// read: the list leaves the face out, and a removal of that font works, as the font is
/// removed (`docs/storage.md`, "Faults of the computer", two copies).
#[test]
fn a_face_that_another_copy_removed_after_the_listing_is_removed_already() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    fs::create_dir_all(&paths.app_support).unwrap();
    for family in ["Booker", "Paging"] {
        let file = dir.path().join(format!("{family}.ttf"));
        fs::write(&file, renamed(family)).unwrap();
        add(&paths, &file).unwrap();
    }
    let booker = family_id("Booker");
    let listing = face_files(&paths).unwrap();
    assert_eq!(listing.len(), 2);
    // The other copy removes Booker after this copy listed the folder.
    remove(&paths, booker).unwrap();
    let fonts = list_of(&listing).unwrap();
    assert_eq!(fonts.len(), 1);
    assert_eq!(fonts[0].family, "Paging");
    remove_of(&listing, booker).unwrap();
    assert_eq!(face_files(&paths).unwrap().len(), 1);
}

/// A face file whose folder went away is not removed by another copy: the list and the
/// removal give the fault of the folder.
#[test]
fn a_face_whose_folder_is_gone_gives_the_fault_of_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    fs::create_dir_all(&paths.app_support).unwrap();
    let file = dir.path().join("Booker.ttf");
    fs::write(&file, renamed("Booker")).unwrap();
    let font = add(&paths, &file).unwrap();
    let listing = face_files(&paths).unwrap();
    fs::remove_dir_all(&paths.app_support).unwrap();
    assert_eq!(
        list_of(&listing).unwrap_err().message,
        Fault::FolderGone.message()
    );
    assert_eq!(
        remove_of(&listing, font.id).unwrap_err().message,
        Fault::FolderGone.message()
    );
}

/// The unlink of a face file that another copy removed between the read and the unlink
/// finds no file: the face is removed already. If the folder went away too, it is the fault
/// of the folder.
#[test]
fn an_unlink_that_finds_no_file_in_a_folder_that_is_there_is_a_removal() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("fonts/a.font");
    fs::create_dir_all(dir.path().join("fonts")).unwrap();
    let missing = io::Error::from(io::ErrorKind::NotFound);
    assert!(gone_already(&file, &missing));
    assert!(!gone_already(
        &file,
        &io::Error::from(io::ErrorKind::PermissionDenied)
    ));
    fs::write(&file, b"x").unwrap();
    assert!(!gone_already(&file, &missing), "the file is there");
    fs::remove_dir_all(dir.path().join("fonts")).unwrap();
    assert!(!gone_already(&file, &missing), "the folder is gone");
}

/// One added font Booker in a new app folder: the paths, and the listing of its face files.
fn one_font(dir: &Path) -> (Paths, Vec<PathBuf>, u64) {
    let paths = Paths::for_home(&dir.join("home"));
    fs::create_dir_all(&paths.app_support).unwrap();
    let file = dir.join("Booker.ttf");
    fs::write(&file, renamed("Booker")).unwrap();
    let font = add(&paths, &file).unwrap();
    let listing = face_files(&paths).unwrap();
    (paths, listing, font.id)
}

/// Another copy removes the face file between the read and the unlink of this copy: the
/// unlink finds no file, the removal works, and it syncs the folder first.
#[test]
fn a_removal_whose_unlink_finds_no_file_works_after_a_sync_of_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, listing, id) = one_font(dir.path());
    let synced = std::cell::RefCell::new(Vec::new());
    remove_of_with(
        &listing,
        id,
        |file| {
            fs::remove_file(file).unwrap();
            Err(io::Error::from(io::ErrorKind::NotFound))
        },
        |folder| {
            synced.borrow_mut().push(folder.to_path_buf());
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(*synced.borrow(), vec![paths.fonts_dir()]);
    assert!(face_files(&paths).unwrap().is_empty());
}

/// The sync of the folder after a removal of another copy fails with a full disk: the
/// removal gives the message of the fault.
#[test]
fn a_sync_after_a_removal_of_another_copy_that_fails_gives_its_fault() {
    let dir = tempfile::tempdir().unwrap();
    let (_, listing, id) = one_font(dir.path());
    let error = remove_of_with(
        &listing,
        id,
        |file| {
            fs::remove_file(file).unwrap();
            Err(io::Error::from(io::ErrorKind::NotFound))
        },
        |_| Err(io::Error::from(io::ErrorKind::StorageFull)),
    )
    .unwrap_err();
    assert_eq!(error.message, Fault::DiskFull.message());
}

/// A removal that removes each face itself does not sync the folder again: the unlink of
/// `fs_temp::remove` synced it.
#[test]
fn a_removal_without_another_copy_syncs_the_folder_only_in_its_unlink() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, listing, id) = one_font(dir.path());
    let synced = std::cell::Cell::new(0);
    remove_of_with(&listing, id, ryn_api::fs_temp::remove, |_| {
        synced.set(synced.get() + 1);
        Ok(())
    })
    .unwrap();
    assert_eq!(synced.get(), 0);
    assert!(face_files(&paths).unwrap().is_empty());
}

/// The folder of fonts goes away between the unlink and the sync, while the app folder
/// stays: the removal gives `fault-folder-gone`, as the read does.
#[test]
fn a_folder_of_fonts_that_goes_away_before_the_sync_gives_the_fault_of_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, listing, id) = one_font(dir.path());
    let error = remove_of_with(
        &listing,
        id,
        |file| {
            fs::remove_file(file).unwrap();
            Err(io::Error::from(io::ErrorKind::NotFound))
        },
        |folder| {
            fs::remove_dir_all(folder).unwrap();
            Err(io::Error::from(io::ErrorKind::NotFound))
        },
    )
    .unwrap_err();
    assert!(paths.app_support.is_dir());
    assert_eq!(error.message, Fault::FolderGone.message());
}

/// Another copy removed the face file before this copy read it: the removal makes no unlink,
/// and it syncs the folder before it says that it worked, as the other copy can be between
/// its unlink and its sync.
#[test]
fn a_removal_whose_read_finds_no_file_syncs_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, listing, id) = one_font(dir.path());
    fs::remove_file(&listing[0]).unwrap();
    let synced = std::cell::RefCell::new(Vec::new());
    remove_of_with(
        &listing,
        id,
        |file| panic!("an unlink of {} that is gone", file.display()),
        |folder| {
            synced.borrow_mut().push(folder.to_path_buf());
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(*synced.borrow(), vec![paths.fonts_dir()]);
}

/// An unlink that fails for another cause stops the removal: a fault of the computer gives
/// its message, another error gives `core-font-not-removed`, and no sync follows.
#[test]
fn an_unlink_that_fails_stops_the_removal_with_its_fault() {
    for (kind, message) in [
        (io::ErrorKind::PermissionDenied, Fault::NoAccess.message()),
        (
            io::ErrorKind::Other,
            text!("core-font-not-removed").to_owned(),
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let (paths, listing, id) = one_font(dir.path());
        let error = remove_of_with(
            &listing,
            id,
            |_| Err(io::Error::from(kind)),
            |folder| panic!("a sync of {} after a failed unlink", folder.display()),
        )
        .unwrap_err();
        assert_eq!(error.message, message, "{kind:?}");
        assert_eq!(face_files(&paths).unwrap(), listing);
    }
}

/// A folder of fonts without the right to search it: the face files are listed, and their
/// reads fail with no access. The list and the removal give the fault, never a removal of
/// another copy.
#[cfg(unix)]
#[test]
fn a_face_in_a_folder_without_access_stops_the_list_and_the_removal() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let (paths, listing, id) = one_font(dir.path());
    fs::set_permissions(paths.fonts_dir(), fs::Permissions::from_mode(0o600)).unwrap();
    let readable = fs::read(&listing[0]).is_ok();
    let list = list_of(&listing);
    let removal = remove_of(&listing, id);
    fs::set_permissions(paths.fonts_dir(), fs::Permissions::from_mode(0o700)).unwrap();
    if readable {
        // The superuser reads every file: the check needs a normal user.
        ryn_test_rules::skip("the test runs as the superuser, who reads every file");
        return;
    }
    assert_eq!(list.unwrap_err().message, Fault::NoAccess.message());
    assert_eq!(removal.unwrap_err().message, Fault::NoAccess.message());
    assert_eq!(face_files(&paths).unwrap(), listing);
}

/// A file of the folder of fonts that fails the check stays when a font goes: the removal
/// takes only the faces of its own font.
#[test]
fn a_removal_leaves_a_file_that_fails_the_check() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, _, id) = one_font(dir.path());
    let bad = paths.fonts_dir().join("bad.font");
    fs::write(&bad, b"not a font").unwrap();
    let listing = face_files(&paths).unwrap();
    assert_eq!(listing.len(), 2);
    remove_of(&listing, id).unwrap();
    assert_eq!(face_files(&paths).unwrap(), vec![bad]);
}

/// The number of a font is stored (the font of the reader settings), so it never changes: the
/// first 8 bytes of the SHA-256 of the family in lower case.
#[test]
fn the_number_of_a_font_stays_the_same() {
    assert_eq!(family_id("Literata"), 0x67f0_306c_d89f_af70);
    assert_eq!(family_id("LITERATA"), family_id("Literata"));
}
