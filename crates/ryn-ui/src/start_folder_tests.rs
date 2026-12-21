use super::*;

/// The variables of a home `/home/ann` with nothing else set.
fn home_only(name: &str) -> Option<OsString> {
    (name == "HOME").then(|| OsString::from("/home/ann"))
}

#[test]
fn the_chooser_opens_in_the_first_folder_that_exists() {
    // A new user of a Linux desktop without the folder Documents: the chooser opened in a
    // folder that did not exist (the robot users, run 5).
    let exists = |path: &Path| path == Path::new("/home/ann/Downloads");
    assert_eq!(
        start_folder(Chooser::Export, None, &home_only, None, &exists),
        PathBuf::from("/home/ann/Downloads")
    );
    let only_home = |path: &Path| path == Path::new("/home/ann");
    assert_eq!(
        start_folder(Chooser::Export, None, &home_only, None, &only_home),
        PathBuf::from("/home/ann")
    );
    let documents = |path: &Path| path.starts_with("/home/ann");
    assert_eq!(
        start_folder(Chooser::Export, None, &home_only, None, &documents),
        PathBuf::from("/home/ann/Documents")
    );
}

#[test]
fn the_folder_of_the_last_export_comes_first() {
    let all = |_: &Path| true;
    let last = Path::new("/media/ann/stick");
    assert_eq!(
        start_folder(Chooser::Export, Some(last), &home_only, None, &all),
        PathBuf::from("/media/ann/stick")
    );
    // A folder of the last export that went away is passed over.
    let not_last = |path: &Path| path != last;
    assert_eq!(
        start_folder(Chooser::Export, Some(last), &home_only, None, &not_last),
        PathBuf::from("/home/ann/Documents")
    );
}

#[test]
fn the_documents_folder_of_the_desktop_comes_before_the_folders_of_the_home() {
    let all = |_: &Path| true;
    // The line of `user-dirs.dirs`, relative to the home.
    let dirs =
        "# A comment\nXDG_DESKTOP_DIR=\"$HOME/Desktop\"\nXDG_DOCUMENTS_DIR=\"$HOME/Dokumente\"\n";
    assert_eq!(
        start_folder(Chooser::Export, None, &home_only, Some(dirs), &all),
        PathBuf::from("/home/ann/Dokumente")
    );
    // An absolute line.
    let dirs = "XDG_DOCUMENTS_DIR=\"/srv/papers\"\n";
    assert_eq!(
        start_folder(Chooser::Export, None, &home_only, Some(dirs), &all),
        PathBuf::from("/srv/papers")
    );
    // A line of the home alone turns the folder off.
    let dirs = "XDG_DOCUMENTS_DIR=\"$HOME/\"\n";
    assert_eq!(
        start_folder(Chooser::Export, None, &home_only, Some(dirs), &all),
        PathBuf::from("/home/ann/Documents")
    );
    // The variable of the environment comes before the file.
    let env = |name: &str| match name {
        "HOME" => Some(OsString::from("/home/ann")),
        "XDG_DOCUMENTS_DIR" => Some(OsString::from("/home/ann/Papiers")),
        _ => None,
    };
    let dirs = "XDG_DOCUMENTS_DIR=\"$HOME/Dokumente\"\n";
    assert_eq!(
        start_folder(Chooser::Export, None, &env, Some(dirs), &all),
        PathBuf::from("/home/ann/Papiers")
    );
}

#[test]
fn the_file_of_the_folders_of_the_desktop_is_in_the_config_folder() {
    assert_eq!(
        user_dirs_file(&home_only),
        Some(PathBuf::from("/home/ann/.config/user-dirs.dirs"))
    );
    let env = |name: &str| match name {
        "HOME" => Some(OsString::from("/home/ann")),
        "XDG_CONFIG_HOME" => Some(OsString::from("/etc/ann")),
        _ => None,
    };
    assert_eq!(
        user_dirs_file(&env),
        Some(PathBuf::from("/etc/ann/user-dirs.dirs"))
    );
    assert_eq!(user_dirs_file(&|_: &str| None), None);
}

#[test]
fn without_a_home_the_profile_of_windows_is_the_home() {
    let env = |name: &str| (name == "USERPROFILE").then(|| OsString::from("/users/ann"));
    let all = |_: &Path| true;
    assert_eq!(
        start_folder(Chooser::Export, None, &env, None, &all),
        PathBuf::from("/users/ann/Documents")
    );
    // Without any folder, the chooser opens where the system wants.
    assert_eq!(
        start_folder(Chooser::Export, None, &|_: &str| None, None, &all),
        PathBuf::new()
    );
}

#[test]
fn add_books_opens_in_the_downloads_folder() {
    let all = |_: &Path| true;
    assert_eq!(
        start_folder(Chooser::Books, None, &home_only, None, &all),
        PathBuf::from("/home/ann/Downloads")
    );
    let dirs = "XDG_DOCUMENTS_DIR=\"$HOME/Dokumente\"\nXDG_DOWNLOAD_DIR=\"$HOME/Herunterladen\"\n";
    assert_eq!(
        start_folder(Chooser::Books, None, &home_only, Some(dirs), &all),
        PathBuf::from("/home/ann/Herunterladen")
    );
    // Without a folder Downloads, the folder Documents.
    let no_downloads = |path: &Path| !path.ends_with("Downloads");
    assert_eq!(
        start_folder(Chooser::Books, None, &home_only, None, &no_downloads),
        PathBuf::from("/home/ann/Documents")
    );
    // The folder of the last books comes first.
    let last = Path::new("/media/ann/books");
    assert_eq!(
        start_folder(Chooser::Books, Some(last), &home_only, None, &all),
        PathBuf::from("/media/ann/books")
    );
}

#[test]
fn an_image_opens_in_the_pictures_folder_and_a_font_in_the_downloads_folder() {
    let all = |_: &Path| true;
    assert_eq!(
        start_folder(Chooser::Images, None, &home_only, None, &all),
        PathBuf::from("/home/ann/Pictures")
    );
    let env = |name: &str| match name {
        "HOME" => Some(OsString::from("/home/ann")),
        "XDG_PICTURES_DIR" => Some(OsString::from("/home/ann/Bilder")),
        _ => None,
    };
    assert_eq!(
        start_folder(Chooser::Images, None, &env, None, &all),
        PathBuf::from("/home/ann/Bilder")
    );
    assert_eq!(
        start_folder(Chooser::Fonts, None, &home_only, None, &all),
        PathBuf::from("/home/ann/Downloads")
    );
    let only_home = |path: &Path| path == Path::new("/home/ann");
    assert_eq!(
        start_folder(Chooser::Fonts, None, &home_only, None, &only_home),
        PathBuf::from("/home/ann")
    );
}

#[test]
fn a_line_of_another_key_is_not_the_folder() {
    // `XDG_DOCUMENTS_DIR_OLD` is not the line of `XDG_DOCUMENTS_DIR`.
    let all = |_: &Path| true;
    let dirs = "XDG_DOCUMENTS_DIR_OLD=\"/srv/old\"\n";
    assert_eq!(
        start_folder(Chooser::Export, None, &home_only, Some(dirs), &all),
        PathBuf::from("/home/ann/Documents")
    );
}

#[test]
fn the_next_prompt_opens_in_the_folder_of_the_chosen_files() {
    assert_eq!(
        folder_of(&[PathBuf::from("/home/ann/Downloads/Dune.epub")]),
        Some(PathBuf::from("/home/ann/Downloads"))
    );
    assert_eq!(folder_of(&[]), None);
}

#[test]
fn the_save_panel_of_an_image_opens_in_the_pictures_folder() {
    let all = |_: &Path| true;
    assert_eq!(
        start_folder(Chooser::SaveImage, None, &home_only, None, &all),
        PathBuf::from("/home/ann/Pictures")
    );
    // The pictures folder of the desktop comes first: a German desktop names it Bilder.
    let dirs = "XDG_DOCUMENTS_DIR=\"$HOME/Dokumente\"\nXDG_PICTURES_DIR=\"$HOME/Bilder\"\n";
    assert_eq!(
        start_folder(Chooser::SaveImage, None, &home_only, Some(dirs), &all),
        PathBuf::from("/home/ann/Bilder")
    );
    // A home without the folder Pictures: the home.
    let only_home = |path: &Path| path == Path::new("/home/ann");
    assert_eq!(
        start_folder(Chooser::SaveImage, None, &home_only, None, &only_home),
        PathBuf::from("/home/ann")
    );
    // Windows: the folder Pictures of the profile.
    let windows = |name: &str| (name == "USERPROFILE").then(|| OsString::from(r"C:\Users\ann"));
    assert_eq!(
        start_folder(Chooser::SaveImage, None, &windows, None, &all),
        PathBuf::from(r"C:\Users\ann").join("Pictures")
    );
}

/// In the App Sandbox, `HOME` is the container of the app. The save and open panels open in
/// the folders of the user, not in the folders of the container: a file that the user saves
/// in the Documents folder of the container is hidden from the user.
#[test]
fn in_the_app_sandbox_the_chooser_opens_in_the_folders_of_the_user() {
    let container = |name: &str| {
        (name == "HOME")
            .then(|| OsString::from("/Users/ann/Library/Containers/com.readwyn.app/Data"))
    };
    let all = |_: &Path| true;
    assert_eq!(
        start_folder(Chooser::Export, None, &container, None, &all),
        PathBuf::from("/Users/ann/Documents")
    );
    assert_eq!(
        start_folder(Chooser::SaveImage, None, &container, None, &all),
        PathBuf::from("/Users/ann/Pictures")
    );
    // A home without the folder Pictures: the home of the user.
    let only_home = |path: &Path| path == Path::new("/Users/ann");
    assert_eq!(
        start_folder(Chooser::SaveImage, None, &container, None, &only_home),
        PathBuf::from("/Users/ann")
    );
    // A home that is not a container stays as it is.
    let other = |name: &str| (name == "HOME").then(|| OsString::from("/Users/ann/Data"));
    assert_eq!(
        start_folder(Chooser::SaveImage, None, &other, None, &all),
        PathBuf::from("/Users/ann/Data/Pictures")
    );
}
