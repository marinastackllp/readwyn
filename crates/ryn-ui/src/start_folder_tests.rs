use super::*;

use gpui::{AppContext as _, TestAppContext};

fn start_folder(
    chooser: Chooser,
    last: Option<&Path>,
    env: &dyn Fn(&str) -> Option<OsString>,
    user_dirs: Option<&str>,
    is_dir: &dyn Fn(&Path) -> bool,
) -> PathBuf {
    candidates(chooser, last, env, user_dirs)
        .into_iter()
        .find(|folder| is_dir(folder))
        .unwrap_or_default()
}

const SHARE_THAT_IS_AWAY: &str = "/mnt/nas/books";

struct Opened(Vec<PathBuf>);

fn click(view: &gpui::Entity<Opened>, cx: &mut TestAppContext) {
    view.update(cx, |_, cx| {
        in_start_folder(
            Chooser::Books,
            Some(Path::new(SHARE_THAT_IS_AWAY)),
            cx,
            |view, folder, _| view.0.push(folder),
        );
    });
    cx.run_until_parked();
}

#[gpui::test]
fn a_last_folder_that_does_not_answer_holds_neither_the_window_nor_the_chooser(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        cx.default_global::<FolderChecks>().is_dir = |folder| {
            if folder == Path::new(SHARE_THAT_IS_AWAY) {
                futures::future::pending().boxed()
            } else {
                futures::future::ready(true).boxed()
            }
        };
    });
    let view = cx.new(|_| Opened(Vec::new()));
    let opened = |cx: &mut TestAppContext| view.read_with(cx, |view, _| view.0.clone());
    click(&view, cx);
    assert_eq!(opened(cx), Vec::<PathBuf>::new());
    cx.executor().advance_clock(FOLDER_ANSWERS_WITHIN);
    cx.run_until_parked();
    let first = opened(cx);
    assert_eq!(first.len(), 1);
    assert_ne!(first[0], Path::new(SHARE_THAT_IS_AWAY));

    click(&view, cx);
    assert_eq!(
        opened(cx).len(),
        2,
        "the folder that did not answer waits no second time"
    );
}

#[gpui::test]
fn a_second_click_during_the_wait_opens_one_chooser(cx: &mut TestAppContext) {
    cx.update(|cx| {
        cx.default_global::<FolderChecks>().is_dir = |_| futures::future::pending().boxed();
    });
    let view = cx.new(|_| Opened(Vec::new()));
    click(&view, cx);
    click(&view, cx);
    for _ in 0..10 {
        cx.executor().advance_clock(FOLDER_ANSWERS_WITHIN);
        cx.run_until_parked();
    }
    assert_eq!(view.read_with(cx, |view, _| view.0.len()), 1);
}

fn home_only(name: &str) -> Option<OsString> {
    (name == "HOME").then(|| OsString::from("/home/ann"))
}

#[test]
fn the_chooser_opens_in_the_first_folder_that_exists() {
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
    let not_last = |path: &Path| path != last;
    assert_eq!(
        start_folder(Chooser::Export, Some(last), &home_only, None, &not_last),
        PathBuf::from("/home/ann/Documents")
    );
}

#[test]
fn the_documents_folder_of_the_desktop_comes_before_the_folders_of_the_home() {
    let all = |_: &Path| true;
    let dirs =
        "# A comment\nXDG_DESKTOP_DIR=\"$HOME/Desktop\"\nXDG_DOCUMENTS_DIR=\"$HOME/Dokumente\"\n";
    assert_eq!(
        start_folder(Chooser::Export, None, &home_only, Some(dirs), &all),
        PathBuf::from("/home/ann/Dokumente")
    );
    let dirs = "XDG_DOCUMENTS_DIR=\"/srv/papers\"\n";
    assert_eq!(
        start_folder(Chooser::Export, None, &home_only, Some(dirs), &all),
        PathBuf::from("/srv/papers")
    );
    let dirs = "XDG_DOCUMENTS_DIR=\"$HOME/\"\n";
    assert_eq!(
        start_folder(Chooser::Export, None, &home_only, Some(dirs), &all),
        PathBuf::from("/home/ann/Documents")
    );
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
    let no_downloads = |path: &Path| !path.ends_with("Downloads");
    assert_eq!(
        start_folder(Chooser::Books, None, &home_only, None, &no_downloads),
        PathBuf::from("/home/ann/Documents")
    );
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
    let dirs = "XDG_DOCUMENTS_DIR=\"$HOME/Dokumente\"\nXDG_PICTURES_DIR=\"$HOME/Bilder\"\n";
    assert_eq!(
        start_folder(Chooser::SaveImage, None, &home_only, Some(dirs), &all),
        PathBuf::from("/home/ann/Bilder")
    );
    let only_home = |path: &Path| path == Path::new("/home/ann");
    assert_eq!(
        start_folder(Chooser::SaveImage, None, &home_only, None, &only_home),
        PathBuf::from("/home/ann")
    );
    let windows = |name: &str| (name == "USERPROFILE").then(|| OsString::from(r"C:\Users\ann"));
    assert_eq!(
        start_folder(Chooser::SaveImage, None, &windows, None, &all),
        PathBuf::from(r"C:\Users\ann").join("Pictures")
    );
}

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
    let only_home = |path: &Path| path == Path::new("/Users/ann");
    assert_eq!(
        start_folder(Chooser::SaveImage, None, &container, None, &only_home),
        PathBuf::from("/Users/ann")
    );
    let other = |name: &str| (name == "HOME").then(|| OsString::from("/Users/ann/Data"));
    assert_eq!(
        start_folder(Chooser::SaveImage, None, &other, None, &all),
        PathBuf::from("/Users/ann/Data/Pictures")
    );
}
