use super::*;

const REGULAR: &[u8] = include_bytes!("../../ryn-ui/assets/fonts/Lexend-Regular.ttf");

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

#[test]
fn a_font_file_that_is_gone_gives_the_message_of_the_fault() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    fs::create_dir_all(&paths.app_support).unwrap();
    let error = add(&paths, &dir.path().join("gone.ttf")).unwrap_err();
    assert_eq!(error.message, Fault::FileGone.message());
    assert!(!paths.fonts_dir().exists());
}

#[test]
fn a_face_that_does_not_read_leaves_the_other_fonts_in_the_list_and_gives_its_fault() {
    let dir = tempfile::tempdir().unwrap();
    let (_, mut listing, id) = one_font(dir.path());
    listing.insert(0, dir.path().join("gone/unread.font"));
    let stored = list_of(&listing);
    assert_eq!(stored.fonts.len(), 1);
    assert_eq!(stored.fonts[0].id, id);
    assert_eq!(stored.fault, Some(Fault::FolderGone.error()));
}

#[cfg(unix)]
#[test]
fn a_face_that_does_not_read_stops_the_removal() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    fs::create_dir_all(&paths.app_support).unwrap();
    let file = dir.path().join("Booker.ttf");
    fs::write(&file, renamed("Booker")).unwrap();
    let font = add(&paths, &file).unwrap().font;
    let faces = face_files(&paths).unwrap();
    assert_eq!(faces.len(), 1);
    fs::set_permissions(&faces[0], fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&faces[0]).is_ok() {
        ryn_test_rules::skip("the test runs as the superuser, who reads every file");
        return;
    }
    let error = remove(&paths, font.id, None).unwrap_err();
    assert_eq!(error.message, Fault::NoAccess.message());
    fs::set_permissions(&faces[0], fs::Permissions::from_mode(0o600)).unwrap();
    remove(&paths, font.id, None).unwrap();
    assert!(face_files(&paths).unwrap().is_empty());
}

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
    remove(&paths, booker, None).unwrap();
    let fonts = list_of(&listing).fonts;
    assert_eq!(fonts.len(), 1);
    assert_eq!(fonts[0].family, "Paging");
    remove_of(&listing, booker).unwrap();
    assert_eq!(face_files(&paths).unwrap().len(), 1);
}

#[test]
fn a_face_whose_folder_is_gone_gives_the_fault_of_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    fs::create_dir_all(&paths.app_support).unwrap();
    let file = dir.path().join("Booker.ttf");
    fs::write(&file, renamed("Booker")).unwrap();
    let font = add(&paths, &file).unwrap().font;
    let listing = face_files(&paths).unwrap();
    fs::remove_dir_all(&paths.app_support).unwrap();
    assert_eq!(
        list_of(&listing).fault.unwrap().message,
        Fault::FolderGone.message()
    );
    assert_eq!(
        remove_of(&listing, font.id).unwrap_err().message,
        Fault::FolderGone.message()
    );
}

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

fn one_font(dir: &Path) -> (Paths, Vec<PathBuf>, u64) {
    let paths = Paths::for_home(&dir.join("home"));
    fs::create_dir_all(&paths.app_support).unwrap();
    let file = dir.join("Booker.ttf");
    fs::write(&file, renamed("Booker")).unwrap();
    let font = add(&paths, &file).unwrap().font;
    let listing = face_files(&paths).unwrap();
    (paths, listing, font.id)
}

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

#[cfg(unix)]
#[test]
fn a_face_in_a_folder_without_access_gives_its_fault_and_stops_the_removal() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let (paths, listing, id) = one_font(dir.path());
    fs::set_permissions(paths.fonts_dir(), fs::Permissions::from_mode(0o600)).unwrap();
    let readable = fs::read(&listing[0]).is_ok();
    let list = list_of(&listing);
    let removal = remove_of(&listing, id);
    fs::set_permissions(paths.fonts_dir(), fs::Permissions::from_mode(0o700)).unwrap();
    if readable {
        ryn_test_rules::skip("the test runs as the superuser, who reads every file");
        return;
    }
    assert!(list.fonts.is_empty());
    assert_eq!(list.fault.unwrap().message, Fault::NoAccess.message());
    assert_eq!(removal.unwrap_err().message, Fault::NoAccess.message());
    assert_eq!(face_files(&paths).unwrap(), listing);
}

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

/// The number of a font is stored (the font of the reader settings), so it never changes.
#[test]
fn the_number_of_a_font_stays_the_same() {
    assert_eq!(family_id("Literata"), 0x67f0_306c_d89f_af70);
    assert_eq!(family_id("LITERATA"), family_id("Literata"));
}
